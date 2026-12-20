# Adding a scene to ASCII Wallpapers

## What a scene is

A scene is a pure function:

```rust
fn my_scene(x: f32, y: f32, t: f32) -> (f32, [f32; 3])
```

- `x` is in height units, centred, about `-0.89..0.89` on a 16:9 screen.
- `y` is `-0.5..0.5`, down is positive.
- `t` is time in seconds.
- Return value: intensity `0..1` and RGB colour `0..1`.

No global state and no randomness sources. Use the helpers in `src/scenes/mod.rs`
(`stars`, `rain_layer`, `star_dust`, `motes`, `water_glints`, `hash2i`, ...).

## Steps

1. Pick a module to host the scene: `calm1..calm5`, `eng1..eng5`, or a new module.
   - New module: create `src/scenes/my.rs`, add `pub mod my;` to `src/scenes/mod.rs`.
2. Write the function in that module.
3. Register it in `SCENES` in `src/scenes/mod.rs`:

```rust
scene!(my, my_scene, "My Scene", Calm, Wind),
```

   - Mood: `Calm` or `Energetic`.
   - Sound: one of `Wind, Ocean, Rain, Night, Fire, Space, City, Forest, None`.
4. Run `cargo build` and `cargo test`.
5. Regenerate the contact sheet: `ascii-wallpapers --contact-sheet docs/scene-N.png`.

## Rules

- Keep the function pure: no I/O, no randomness, no time-based state.
- Clamp outputs to `0..1`.
- Test with `--render <index> out.png 1280 720 8.0`.
- Add a golden hash by running `--scene-hashes` and updating `tests/scene_hashes.txt`.
