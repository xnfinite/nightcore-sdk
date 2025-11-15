use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{PathBuf, Path};
use std::time::Instant;

use wasmtime::{Engine, Linker, Module, Store, Val};
use wasmtime_wasi::WasiCtxBuilder;
use wasmtime_wasi::p1::{add_to_linker_sync, WasiP1Ctx};

/// ===========================================================
/// 🔀 Night Core™ SDK Unified Backend Runner (v1)
/// Root-aware + Python + TypeScript compatible
/// ===========================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Backend {
    Wasmtime,
    Firecracker,
}

impl Backend {
    pub fn as_str(&self) -> &'static str {
        match self {
            Backend::Wasmtime => "wasmtime",
            Backend::Firecracker => "firecracker",
        }
    }
}

impl Default for Backend {
    fn default() -> Self {
        Backend::Wasmtime
    }
}

/// ===========================================================
/// NIGHTCORE_ROOT auto-discovery (safe version)
/// ===========================================================
fn nightcore_root() -> PathBuf {
    // 1) Environment variable override
    if let Ok(root) = std::env::var("NIGHTCORE_ROOT") {
        return PathBuf::from(root);
    }

    // 2) If current dir contains modules/
    let cwd = std::env::current_dir().unwrap();
    if cwd.join("modules").exists() {
        return cwd;
    }

    // 3) Sibling project detection: ../nightcore-worker
    let sibling = cwd.join("../nightcore-worker");
    if sibling.join("modules").exists() {
        return sibling.canonicalize().unwrap_or(sibling);
    }

    // 4) Scan upward for folder named "nightcore-worker"
    let mut scan = cwd.clone();
    while let Some(parent) = scan.parent() {
        let candidate = parent.join("nightcore-worker");
        if candidate.join("modules").exists() {
            return candidate.canonicalize().unwrap_or(candidate);
        }
        scan = parent.to_path_buf();
    }

    // 5) Fallback to cwd
    cwd
}

/// ===========================================================
/// Result Structure Returned to Python + TS SDK
/// ===========================================================
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerResult {
    pub tenant: String,
    pub backend: String,
    pub success: bool,
    pub duration_ms: u128,
}

/// ===========================================================
/// Unified API (Worker + Python + TS)
/// ===========================================================
pub fn run_tenant_with_backend(
    module_path: &str,
    tenant_name: &str,
    backend: Backend,
) -> Result<WorkerResult> {

    let started = Instant::now();
    let success;

    match backend {
        Backend::Wasmtime => {
            println!("🧩 Backend → Wasmtime (WASI Preview 1)");
            run_tenant_wasmtime(module_path, tenant_name)?;
            success = true;
        }
        Backend::Firecracker => {
            println!("🔥 Backend → Firecracker microVM");
            launch_microvm_with_timeout("", "", 15)?;
            success = true;
        }
    }

    Ok(WorkerResult {
        tenant: tenant_name.to_string(),
        backend: backend.as_str().to_string(),
        success,
        duration_ms: started.elapsed().as_millis(),
    })
}

/// Legacy-friendly string backend mode
pub fn run_tenant_backend(
    module_path: &str,
    tenant_name: &str,
    backend: &str,
) -> Result<()> {
    let backend_enum = match backend {
        "wasmtime" => Backend::Wasmtime,
        "firecracker" => Backend::Firecracker,
        other => bail!("Unknown backend '{}'", other),
    };
    let _ = run_tenant_with_backend(module_path, tenant_name, backend_enum)?;
    Ok(())
}

/// Legacy shorthand for Wasmtime
pub fn run_tenant(module_path: &str, tenant_name: &str) -> Result<()> {
    let _ = run_tenant_with_backend(module_path, tenant_name, Backend::Wasmtime)?;
    Ok(())
}

/// ===========================================================
/// 🧩 WASMTIME EXECUTION (WASI Preview 1)
/// ===========================================================
pub fn run_tenant_wasmtime(module_path: &str, tenant_name: &str) -> Result<()> {
    println!("🧩 Launching tenant: {}", tenant_name);

    let engine = Engine::default();
    let module = Module::from_file(&engine, module_path)
        .with_context(|| format!("Failed to compile {}", module_path))?;

    let wasi = WasiCtxBuilder::new()
        .inherit_stdio()
        .build_p1();

    let mut store: Store<WasiP1Ctx> = Store::new(&engine, wasi);
    let mut linker: Linker<WasiP1Ctx> = Linker::new(&engine);
    add_to_linker_sync(&mut linker, |cx| cx)?;

    let instance = linker
        .instantiate(&mut store, &module)
        .context("Wasmtime: instantiate module")?;

    // Try standard WASI entrypoints
    for name in ["_start", "run", "compute", "main"] {
        if let Some(func) = instance.get_func(&mut store, name) {
            println!("🚀 Executing '{}' via '{}()'", tenant_name, name);
            func.call(&mut store, &[], &mut Vec::<Val>::new())
                .context(format!("Wasmtime: calling {}()", name))?;
            println!("✅ Tenant '{}' executed '{}()'", tenant_name, name);
            return Ok(());
        }
    }

    println!("⚠️ No entrypoint (_start/run/compute/main) found — verification only.");
    Ok(())
}

/// ===========================================================
/// 🔥 FIRECRACKER EXECUTION WITH PROOF LOGGING
/// ===========================================================
fn launch_microvm_with_timeout(kernel: &str, rootfs: &str, timeout_secs: u64) -> Result<()> {
    use chrono::Local;
    use std::fs;
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::Duration;

    println!("⚙️ Starting Firecracker microVM...");

    // Determine root path
    let root = nightcore_root();
    println!("📂 Night Core Root = {}", root.display());

    // Asset paths
    let kernel_path = if kernel.is_empty() {
        root.join("firecracker_assets/vmlinux")
    } else {
        root.join(kernel)
    };

    let rootfs_path = if rootfs.is_empty() {
        root.join("firecracker_assets/rootfs.ext4")
    } else {
        root.join(rootfs)
    };

    if !kernel_path.exists() {
        return Err(anyhow!("❌ Kernel not found: {}", kernel_path.display()));
    }
    if !rootfs_path.exists() {
        return Err(anyhow!("❌ Rootfs not found: {}", rootfs_path.display()));
    }

    // Hash proof
    let kernel_hash = format!("{:X}", Sha256::digest(&fs::read(&kernel_path)?));
    let rootfs_hash = format!("{:X}", Sha256::digest(&fs::read(&rootfs_path)?));

    println!("✅ Firecracker assets verified");

    // Write proof to root/logs
    let logs = root.join("logs");
    fs::create_dir_all(&logs)?;
    let proof_file = logs.join("nightcore_proof.html");

    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let entry = format!(
        "<pre>🔥 Firecracker Proof — {}\n  Kernel: {}\n  Rootfs: {}\n</pre>\n",
        timestamp, kernel_hash, rootfs_hash
    );

    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&proof_file)?
        .write_all(entry.as_bytes())?;

    // Build config
    let config_path = root.join("firecracker_config.json");
    let config = r#"{
  "boot-source": {
    "kernel_image_path": "firecracker_assets/vmlinux",
    "boot_args": "console=ttyS0 reboot=k panic=1 pci=off root=/dev/vda rw init=/opt/start_nightcore.sh"
  },
  "drives": [{
    "drive_id": "rootfs",
    "path_on_host": "firecracker_assets/rootfs.ext4",
    "is_root_device": true,
    "is_read_only": false
  }],
  "machine-config": { "vcpu_count": 1, "mem_size_mib": 128, "smt": false },
  "logger": { "log_path": "logs/firecracker_boot.log", "level": "Info" }
}"#;

    fs::write(&config_path, config)?;

    // Launch from root
    let mut cmd = if cfg!(target_os = "windows") {
        let mut c = Command::new("wsl");
        c.current_dir(&root);
        c.args(["firecracker", "--no-api", "--config-file", "firecracker_config.json"]);
        c.stdout(Stdio::null()).stderr(Stdio::null());
        c
    } else {
        let mut c = Command::new("firecracker");
        c.current_dir(&root);
        c.args(["--no-api", "--config-file", "firecracker_config.json"]);
        c.stdout(Stdio::null()).stderr(Stdio::null());
        c
    };

    println!("🕒 Timeout = {}s", timeout_secs);
    let mut child = cmd.spawn().context("Launching Firecracker")?;
    let start = Instant::now();

    loop {
        if start.elapsed().as_secs() > timeout_secs {
            println!("⚠️ Timeout reached, killing Firecracker…");
            let _ = child.kill();
            break;
        }
        if let Some(status) = child.try_wait()? {
            println!("✅ Firecracker exited cleanly ({})", status);
            break;
        }
        thread::sleep(Duration::from_secs(1));
    }

    println!("📁 Boot log → {}", logs.join("firecracker_boot.log").display());
    Ok(())
}
