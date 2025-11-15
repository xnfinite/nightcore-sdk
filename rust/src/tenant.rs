use serde::{Deserialize, Serialize};
use std::path::Path;

/// Basic tenant manifest for Night Core SDK.
///
/// Extended to carry hash/signature fields and policy info
/// so it can be shared across Rust, Python, and TypeScript.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestPolicy {
    pub allow_network: bool,
    pub max_memory_mb: u64,
    pub max_fuel: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantManifest {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub author: Option<String>,

    #[serde(default)]
    pub wasm_sha256: Option<String>,
    #[serde(default)]
    pub signature_b64: Option<String>,
    #[serde(default)]
    pub public_key_b64: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub policy: Option<ManifestPolicy>,
}

impl TenantManifest {
    /// Legacy loader (kept): returns Option instead of Result.
    pub fn load_from(dir: &str) -> Option<Self> {
        let manifest_path = format!("{}/manifest.json", dir);
        let contents = std::fs::read_to_string(&manifest_path).ok()?;
        serde_json::from_str::<TenantManifest>(&contents).ok()
    }
}

/// New helpers (Result-based), useful for bindings.
pub fn load_manifest_from_dir<P: AsRef<Path>>(dir: P) -> anyhow::Result<TenantManifest> {
    use anyhow::Context;
    let dir = dir.as_ref();
    let manifest_path = dir.join("manifest.json");
    let contents = std::fs::read_to_string(&manifest_path)
        .with_context(|| format!("reading manifest {}", manifest_path.display()))?;
    let manifest: TenantManifest = serde_json::from_str(&contents)
        .with_context(|| format!("parsing manifest {}", manifest_path.display()))?;
    Ok(manifest)
}

pub fn save_manifest_to_dir<P: AsRef<Path>>(
    dir: P,
    manifest: &TenantManifest,
) -> anyhow::Result<()> {
    use anyhow::Context;
    use std::fs;

    let dir = dir.as_ref();
    let manifest_path = dir.join("manifest.json");
    let json = serde_json::to_string_pretty(manifest)?;
    fs::write(&manifest_path, json)
        .with_context(|| format!("writing manifest {}", manifest_path.display()))?;
    Ok(())
}
