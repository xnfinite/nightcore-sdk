use nightcore_sdk::runner::run_tenant;
use std::{env, path::PathBuf};

fn main() -> anyhow::Result<()> {
    let wasm_path = resolve_wasm_path()?;
    let tenant_name = wasm_path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");

    println!("🚀 Running tenant: {}", tenant_name);
    run_tenant(wasm_path.to_str().unwrap(), tenant_name)?;
    println!("✅ Tenant '{}' executed successfully.", tenant_name);
    Ok(())
}

fn resolve_wasm_path() -> anyhow::Result<PathBuf> {
    // 1️⃣ CLI arg takes priority
    if let Some(arg) = env::args().nth(1) {
        return Ok(PathBuf::from(arg));
    }

    // 2️⃣ Environment variable NIGHTCORE_MODULES
    if let Ok(mods) = env::var("NIGHTCORE_MODULES") {
        return Ok(PathBuf::from(&mods)
            .join("tenantA-hello")
            .join("module.wasm"));
    }

    // 3️⃣ Repo-relative default (SDK next to Worker)
    let sdk_root = env::current_dir()?;
    let wasm = sdk_root
        .join("..")
        .join("nightcore-worker")
        .join("modules")
        .join("tenantA-hello")
        .join("module.wasm");
    if wasm.exists() {
        return Ok(wasm);
    }

    // 4️⃣ Home-based fallback
    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("No home directory found"))?;
    Ok(home
        .join("source")
        .join("repos")
        .join("nightcore-worker")
        .join("modules")
        .join("tenantA-hello")
        .join("module.wasm"))
}
