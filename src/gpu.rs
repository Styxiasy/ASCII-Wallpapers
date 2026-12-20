//! Optional GPU (wgpu) rendering proof-of-concept.
//!
//! Renders a single animated scene to a PNG using a WGSL compute shader.
//! This is a first step toward moving the per-pixel field evaluation to the
//! GPU; it does not yet replace the CPU renderer.

use std::borrow::Cow;

pub fn render_png(w: usize, h: usize, t: f32, path: &str) -> Result<(), String> {
    pollster::block_on(render_async(w, h, t, path))
}

async fn render_async(w: usize, h: usize, t: f32, path: &str) -> Result<(), String> {
    use wgpu::util::DeviceExt;

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: true,
        })
        .await
        .ok_or_else(|| "No GPU adapter available".to_string())?;

    let (device, queue) = adapter
        .request_device(
            &wgpu::DeviceDescriptor {
                label: Some("ascii-gpu"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
            },
            None,
        )
        .await
        .map_err(|e| format!("Device request failed: {e}"))?;

    // Storage buffer holding one u32 per pixel (rgba packed).
    let size = (w * h * 4) as u64;
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("output"),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("scene"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER)),
    });

    // Uniform buffer for width/height/time.
    let uniform_data: [u32; 4] = [w as u32, h as u32, t.to_bits(), 0];
    let uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("uniforms"),
        contents: bytemuck::cast_slice(&uniform_data),
        usage: wgpu::BufferUsages::UNIFORM,
    });

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bg"),
        layout: &bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output.as_entire_binding(),
            },
        ],
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("pl"),
        bind_group_layouts: &[&bind_group_layout],
        push_constant_ranges: &[],
    });

    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("cp"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: "main",
        compilation_options: Default::default(),
        cache: None,
    });

    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("enc") });
    {
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("cpass"),
            timestamp_writes: None,
        });
        cpass.set_pipeline(&pipeline);
        cpass.set_bind_group(0, &bind_group, &[]);
        cpass.dispatch_workgroups((w as u32 + 7) / 8, (h as u32 + 7) / 8, 1);
    }

    // Copy output buffer to a staging buffer for readback.
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("staging"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&output, 0, &staging, 0, size);
    queue.submit(Some(encoder.finish()));

    // Map staging buffer.
    let slice = staging.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv()
        .map_err(|_| "map channel closed".to_string())?
        .map_err(|e| format!("map failed: {e}"))?;

    let data = slice.get_mapped_range();
    let pixels: &[u32] = bytemuck::cast_slice(&data);

    // Save as PNG.
    let mut rgb = Vec::with_capacity(w * h * 3);
    for p in pixels {
        rgb.push(((p >> 16) & 0xff) as u8);
        rgb.push(((p >> 8) & 0xff) as u8);
        rgb.push((p & 0xff) as u8);
    }
    let img = image::RgbImage::from_raw(w as u32, h as u32, rgb).ok_or("Bad image buffer.")?;
    img.save(path)
        .map_err(|e| format!("Cannot write {path}: {e}"))?;
    staging.unmap();
    Ok(())
}

const SHADER: &str = r#"
struct U { width: u32, height: u32, time: u32, _pad: u32 }
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    if (x >= u.width || y >= u.height) { return; }
    let fx = (f32(x) / f32(u.width)) * 2.0 - 1.0;
    let fy = (f32(y) / f32(u.height)) * 2.0 - 1.0;
    let t = bitcast<f32>(u.time);
    // Plasma-ish animated field.
    let v = 0.5 + 0.5 * sin(fx * 6.0 + t * 1.2) * cos(fy * 5.0 - t * 0.9)
          + 0.25 * sin((fx + fy) * 8.0 + t * 2.0);
    let r = u32(clamp((0.3 + 0.7 * v) * 255.0, 0.0, 255.0));
    let g = u32(clamp((0.1 + 0.5 * (1.0 - v)) * 255.0, 0.0, 255.0));
    let b = u32(clamp((0.4 + 0.6 * sin(v * 3.14 + t)) * 255.0, 0.0, 255.0));
    out[y * u.width + x] = (r << 16) | (g << 8) | b;
}
"#;
