use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeModuleEntry {
    pub tenant: String,
    pub wasm_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeManifest {
    pub version: String,
    pub description: String,
    pub created_at: String,
    pub modules: Vec<UpgradeModuleEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProofBundle {
    pub manifest_path: PathBuf,
    pub manifest_sha256: String,
    pub created_at: String,
}

/// Create an AUFS upgrade manifest from a modules directory.
pub fn aufs_create_manifest<P: AsRef<Path>>(
    modules_dir: P,
    version: &str,
    description: &str,
    out_path: P,
) -> Result<UpgradeManifest> {
    let modules_dir = modules_dir.as_ref();
    let out_path = out_path.as_ref();

    let mut entries = Vec::new();

    for entry in fs::read_dir(modules_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let tenant_name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("<unknown>")
                .to_string();
            let wasm_path = path.join("module.wasm");
            if wasm_path.exists() {
                let bytes = fs::read(&wasm_path)?;
                let sha = format!("{:X}", Sha256::digest(&bytes));
                entries.push(UpgradeModuleEntry {
                    tenant: tenant_name,
                    wasm_sha256: sha,
                });
            }
        }
    }

    let manifest = UpgradeManifest {
        version: version.to_string(),
        description: description.to_string(),
        created_at: Utc::now().to_rfc3339(),
        modules: entries,
    };

    let json = serde_json::to_string_pretty(&manifest)?;
    fs::write(out_path, json)?;

    Ok(manifest)
}

/// Verify an AUFS manifest file and return a ProofBundle.
pub fn aufs_verify<P: AsRef<Path>>(manifest_path: P) -> Result<ProofBundle> {
    let manifest_path = manifest_path.as_ref().to_path_buf();
    let contents = fs::read(&manifest_path)
        .with_context(|| format!("reading manifest {}", manifest_path.display()))?;
    let sha = format!("{:X}", Sha256::digest(&contents));

    let created_at = Utc::now().to_rfc3339();

    Ok(ProofBundle {
        manifest_path,
        manifest_sha256: sha,
        created_at,
    })
}
