use nightcore_sdk::verifier::verify_module;
use nightcore_sdk::runner::run_tenant;
use std::{env, fs, path::PathBuf};


fn main() -> anyhow::Result<()> {
    let modules_dir = resolve_modules_root()?;
    println!("🔍 Verifying tenants under: {}", modules_dir.display());

    let mut total = 0usize;
    let mut passed = 0usize;

    for entry in fs::read_dir(&modules_dir)? {
        let entry = entry?;
        let tenant_dir = entry.path();
        if !tenant_dir.is_dir() { continue; }

        let wasm = tenant_dir.join("module.wasm");
        if !wasm.exists() { continue; }

        total += 1;
        let tenant_name = entry.file_name().to_string_lossy().into_owned();

        match verify_module(&wasm) {
            Ok(hash) => {
                println!("✅ [{}] verification OK (SHA-256: {})", tenant_name, hash);
                if let Err(e) = run_tenant(wasm.to_str().unwrap(), &tenant_name) {
                    eprintln!("❌ [{}] execution failed: {e}", tenant_name);
                } else {
                    println!("✨ [{}] executed successfully.\n", tenant_name);
                    passed += 1;
                }
            }
            Err(e) => eprintln!("❌ [{}] verification failed: {e}", tenant_name),
        }
    }

    println!("\n📊 Verify→Run summary: {}/{} tenants verified and executed.", passed, total);
    if total == 0 { println!("ℹ️ No tenants found. Ensure each folder contains a module.wasm."); }
    Ok(())
}

fn resolve_modules_root() -> anyhow::Result<PathBuf> {
    // 1) CLI
    if let Some(arg) = env::args().nth(1) {
        return Ok(PathBuf::from(arg));
    }
    // 2) ENV
    if let Ok(mods) = env::var("NIGHTCORE_MODULES") {
        return Ok(PathBuf::from(mods));
    }
    // 3) Repo-relative
    let sdk_root = env::current_dir()?;
    let guess = sdk_root.join("..").join("nightcore-worker").join("modules");
    if guess.exists() { return Ok(guess); }
    // 4) Home guess
    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("No home directory"))?;
    Ok(home.join("source").join("repos").join("nightcore-worker").join("modules"))
}
