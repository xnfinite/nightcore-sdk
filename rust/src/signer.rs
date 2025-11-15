use anyhow::{anyhow, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use ed25519_dalek::{Signature, SigningKey, Signer};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

/// ===========================================================
/// ✍️ Night Core™ SDK — Tenant Module Signer
/// ===========================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedArtifacts {
    pub signature_b64: String,
    pub public_key_b64: String,
    pub sha256_hex: String,
}

/// Low-level helper for signing arbitrary WASM bytes with a base64 key.
pub fn sign_wasm_bytes(module_bytes: &[u8], key_b64: &str) -> Result<SignedArtifacts> {
    let sk_bytes = STANDARD
        .decode(key_b64.trim())
        .context("Private key is not valid base64")?;

    if sk_bytes.len() != 32 {
        return Err(anyhow!(
            "Invalid private key length: expected 32 bytes after base64 decode, got {}",
            sk_bytes.len()
        ));
    }

    let signing_key = SigningKey::from_bytes(&sk_bytes.try_into().unwrap());
    let verifying_key = signing_key.verifying_key();

    let signature: Signature = signing_key
        .try_sign(module_bytes)
        .context("Failed to sign module bytes")?;

    let sha_hex = format!("{:x}", Sha256::digest(module_bytes));

    Ok(SignedArtifacts {
        signature_b64: STANDARD.encode(signature.to_bytes()),
        public_key_b64: STANDARD.encode(verifying_key.to_bytes()),
        sha256_hex: sha_hex,
    })
}

/// High-level helper: sign module.wasm under a directory with a key file.
///
/// Produces:
///   - module.sig
///   - pubkey.b64
///   - module.sha256
pub fn sign_module_dir(dir: &Path, key_path: &Path) -> Result<SignedArtifacts> {
    let module_path = dir.join("module.wasm");

    let module_bytes = fs::read(&module_path)
        .with_context(|| format!("Failed to read {}", module_path.display()))?;

    let key_b64 = fs::read_to_string(key_path)
        .with_context(|| format!("Failed to read key {}", key_path.display()))?;

    let artifacts = sign_wasm_bytes(&module_bytes, &key_b64)?;

    let sig_path = dir.join("module.sig");
    let pub_path = dir.join("pubkey.b64");
    let sha_path = dir.join("module.sha256");

    fs::write(&sig_path, &artifacts.signature_b64)?;
    fs::write(&pub_path, &artifacts.public_key_b64)?;
    fs::write(&sha_path, format!("{}\n", artifacts.sha256_hex))?;

    println!("✅ Signed module:");
    println!("   - {}", sig_path.display());
    println!("   - {}", pub_path.display());
    println!("   - {}", sha_path.display());

    Ok(artifacts)
}

/// Legacy Worker-compatible API name (kept for compatibility).
pub fn sign_tenant(dir: &Path, key_path: &Path) -> Result<()> {
    let _ = sign_module_dir(dir, key_path)?;
    Ok(())
}
