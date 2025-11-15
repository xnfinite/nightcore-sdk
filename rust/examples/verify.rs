use nightcore_sdk::verifier::verify_module;
use std::{env, path::{Path, PathBuf}};

fn main() -> anyhow::Result<()> {
    let wasm = resolve_wasm_path()?;
    println!("🔍 Verifying module: {}", wasm.display());
    let hash = verify_module(&wasm)?;
    println!("✅ Hash verified: {}", hash);
    Ok(())
}

fn resolve_wasm_path() -> anyhow::Result<PathBuf> {
    // 1) CLI
    if let Some(arg) = env::args().nth(1) {
        return Ok(PathBuf::from(arg));
    }
    // 2) ENV
    if let Ok(mods) = env::var("NIGHTCORE_MODULES") {
        return Ok(Path::new(&mods).join("tenantA-hello").join("module.wasm"));
    }
    // 3) Repo-relative (SDK sibling)
    let sdk_root = env::current_dir()?;
    let wasm = sdk_root
        .join("..").join("nightcore-worker")
        .join("modules").join("tenantA-hello").join("module.wasm");
    if wasm.exists() { return Ok(wasm); }
    // 4) Home guess
    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("No home directory"))?;
    Ok(home.join("source").join("repos").join("nightcore-worker")
        .join("modules").join("tenantA-hello").join("module.wasm"))
}
