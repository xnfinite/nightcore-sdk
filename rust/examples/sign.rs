use nightcore_sdk::signer::sign_tenant;
use std::{env, path::{Path, PathBuf}};

fn main() -> anyhow::Result<()> {
    let (tenant_dir, key_path) = resolve_paths()?;

    println!("🔧 Using tenant dir: {}", tenant_dir.display());
    println!("🔑 Using key: {}", key_path.display());

    sign_tenant(&tenant_dir, &key_path)?;
    println!("✅ Signing complete.");
    Ok(())
}

fn resolve_paths() -> anyhow::Result<(PathBuf, PathBuf)> {
    // 1) CLI args
    if let (Some(t), Some(k)) = (env::args().nth(1), env::args().nth(2)) {
        return Ok((PathBuf::from(t), PathBuf::from(k)));
    }

    // 2) ENV vars
    if let (Ok(mods), Ok(keys)) = (env::var("NIGHTCORE_MODULES"), env::var("NIGHTCORE_KEYS")) {
        let tenant = Path::new(&mods).join("tenantA-hello");
        let key = Path::new(&keys).join("maintainers").join("admin1.key");
        return Ok((tenant, key));
    }

    // 3) Repo-relative (SDK ↔ Worker are siblings)
    let sdk_root = env::current_dir()?;
    let worker_root = sdk_root.join("..").join("nightcore-worker");
    let tenant = worker_root.join("modules").join("tenantA-hello");
    let key = worker_root.join("keys").join("maintainers").join("admin1.key");
    if tenant.exists() && key.exists() {
        return Ok((tenant, key));
    }

    // 4) Home-based guess: $HOME/source/repos/nightcore-worker/...
    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("No home directory"))?;
    let worker = home.join("source").join("repos").join("nightcore-worker");
    let tenant = worker.join("modules").join("tenantA-hello");
    let key = worker.join("keys").join("maintainers").join("admin1.key");
    Ok((tenant, key))
}
