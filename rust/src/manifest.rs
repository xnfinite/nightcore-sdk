use crate::{ManifestPolicy, TenantManifest};
use chrono::Utc;
use anyhow::Result;

/// Build a TenantManifest from core parameters and artifacts.
pub fn build_tenant_manifest(
    name: &str,
    version: &str,
    description: Option<String>,
    author: Option<String>,
    wasm_sha256: String,
    signature_b64: String,
    public_key_b64: String,
    policy: Option<ManifestPolicy>,
) -> Result<TenantManifest> {
    let created_at = Utc::now().to_rfc3339();

    Ok(TenantManifest {
        name: name.to_string(),
        version: version.to_string(),
        description,
        author,
        wasm_sha256: Some(wasm_sha256),
        signature_b64: Some(signature_b64),
        public_key_b64: Some(public_key_b64),
        created_at: Some(created_at),
        policy,
    })
}
