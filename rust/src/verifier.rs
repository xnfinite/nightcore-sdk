use anyhow::{anyhow, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::{Path, PathBuf}};

/// ===========================================================
/// 🔐 Night Core™ SDK — Module Verification (v1)
/// ===========================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    pub module_path: PathBuf,
    pub sha256_hex: String,
    pub signature_ok: bool,
    pub size_bytes: u64,
}

/// Detailed verifier returning a structured result.
pub fn verify_module_detailed<P: AsRef<Path>>(module_path: P) -> Result<VerificationResult> {
    let module_path = module_path.as_ref().to_path_buf();

    // Paths
    let base_dir = module_path
        .parent()
        .unwrap_or_else(|| Path::new("."));
    let sig_path = base_dir.join("module.sig");
    let pubkey_path = base_dir.join("pubkey.b64");

    // Read files
    let wasm_bytes = fs::read(&module_path)
        .with_context(|| format!("reading module: {}", module_path.display()))?;

    let sig_b64 = fs::read_to_string(&sig_path)
        .with_context(|| format!("reading signature: {}", sig_path.display()))?;
    let pub_b64 = fs::read_to_string(&pubkey_path)
        .with_context(|| format!("reading pubkey: {}", pubkey_path.display()))?;

    // Decode signature and pubkey
    let sig_bytes: [u8; 64] = STANDARD
        .decode(sig_b64.trim())?
        .try_into()
        .map_err(|_| anyhow!("invalid signature length (expected 64 bytes)"))?;
    let pub_bytes: [u8; 32] = STANDARD
        .decode(pub_b64.trim())?
        .try_into()
        .map_err(|_| anyhow!("invalid pubkey length (expected 32 bytes)"))?;

    let sig = Signature::from_bytes(&sig_bytes);
    let vk = VerifyingKey::from_bytes(&pub_bytes)
        .context("invalid verifying key")?;

    vk.verify(&wasm_bytes, &sig)
        .context("signature verification failed")?;

    let sha_hex = format!("{:X}", Sha256::digest(&wasm_bytes));

    println!("✅ VERIFIED: {}", module_path.display());
    println!("  • Signature: OK (Ed25519)");
    println!("  • SHA-256: {}", sha_hex);
    println!("  • Size: {} bytes", wasm_bytes.len());

    Ok(VerificationResult {
        module_path,
        sha256_hex: sha_hex,
        signature_ok: true,
        size_bytes: wasm_bytes.len() as u64,
    })
}

/// Legacy API (kept): returns SHA-256 hex.
pub fn verify_module<P: AsRef<Path>>(module_path: P) -> Result<String> {
    let result = verify_module_detailed(module_path)?;
    Ok(result.sha256_hex)
}

/// Verify all tenants under /modules automatically.
pub fn verify_all_modules<P: AsRef<Path>>(modules_root: P) -> Result<()> {
    let root = modules_root.as_ref();

    if !root.exists() {
        return Err(anyhow!("modules directory not found: {}", root.display()));
    }

    let mut total = 0;
    let mut passed = 0;

    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let wasm_path = path.join("module.wasm");
            if wasm_path.exists() {
                total += 1;
                match verify_module(&wasm_path) {
                    Ok(_) => passed += 1,
                    Err(e) => eprintln!("❌ {} failed: {}", path.display(), e),
                }
            }
        }
    }

    println!(
        "\n📊 Verification summary: {}/{} modules verified successfully.",
        passed, total
    );

    Ok(())
}
