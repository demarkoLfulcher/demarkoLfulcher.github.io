//! Compiles the library to WebAssembly, into `pkg/`.

use crate::{write, Result};
use std::{fs, process::Command};

const BUILT: &str = "target/wasm32-unknown-unknown/wasm/site.wasm";

pub fn wasm() -> Result {
    run("cargo", &["build", "--lib", "--target", "wasm32-unknown-unknown", "--profile", "wasm"])?;
    run("wasm-bindgen", &[BUILT, "--target", "web", "--no-typescript", "--out-dir", "pkg", "--out-name", "site"])?;
    run("wasm-opt", &["-Oz", "pkg/site_bg.wasm", "-o", "pkg/site_bg.wasm"])?;
    write("pkg/source.txt", source_hash()?)?;
    let size = fs::metadata("pkg/site_bg.wasm").map_err(|e| e.to_string())?.len();
    println!("pkg/site_bg.wasm is {} KB. Now run `cargo site build`.", size / 1024);
    Ok(())
}

/// Identifies the code that the WebAssembly module was built from.
pub fn source_hash() -> Result<String> {
    let mut code = vec![];
    for path in ["src/lib.rs", "src/markdown.rs", "src/web.rs", "Cargo.toml", "Cargo.lock"] {
        code.extend(fs::read(path).map_err(|e| format!("{path}: {e}"))?);
    }
    Ok(site::hash(&code))
}

fn run(program: &str, args: &[&str]) -> Result {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("couldn't start `{program}` ({e}). Run this inside `nix develop`."))?;
    status.success().then_some(()).ok_or_else(|| format!("`{program}` failed"))
}
