//! Пересборка при изменении шейдера. WESL: `cargo install wesl-cli` → `wesl compile …` или см.
//! https://wesl-lang.dev/docs/Getting-Started-Rust

fn main() {
    println!("cargo:rerun-if-changed=assets/shaders/grid_highlight.wgsl");
    println!("cargo:rerun-if-changed=src/wesl/package/main.wesl");
}
