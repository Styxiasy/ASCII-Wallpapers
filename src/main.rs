//! ASCII Wallpapers - animated ASCII-art wallpapers.

mod app;
mod audio;
mod canvas;
mod export;
mod font;
mod image_ascii;
mod mathx;
mod panels;
mod panels_media;
mod scenes;
mod security;
mod ui;
mod wallpaper;

use std::env;

fn main() {
    // headless render mode
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        // delegate to app headless
        app::run_headless(&args);
        return;
    }
    app::run();
}
