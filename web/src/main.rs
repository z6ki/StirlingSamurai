//! Browser front end: loading, input, drawing and sound. Build it with `./build.sh`.
#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
use app::window;

#[cfg(target_arch = "wasm32")]
#[macroquad::main(window)]
async fn main() {
    app::run().await
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("This game runs in the browser: build it with ./build.sh and serve dist/.");
}
