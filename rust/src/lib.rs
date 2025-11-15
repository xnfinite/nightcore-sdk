//! 🧩 Night Core™ SDK — Unified Rust API
//!
//! Provides signing, verification, manifest handling, and
//! backend execution (Wasmtime + Firecracker).
//!
//! This is the API surface that Python/TypeScript bindings
//! will be generated from.

use anyhow::{anyhow, Result};
use std::path::Path;

// Public modules (still available for low-level use)
pub mod tenant;
pub mod verifier;
pub mod signer;
pub mod runner;
pub mod manifest;
pub mod aufs;

// Re-export existing APIs so nothing breaks for old callers.
pub use tenant::*;
pub use verifier::*;
pub use signer::*;
pub use runner::*;
pub use manifest::*;
pub use aufs::*;

/// Initialize the Night Core SDK environment.
///
/// Safe to call once per application. Currently just logs;
/// later this can prepare global config, logging, etc.
pub fn init() -> Result<()> {
    println!("🔧 Night Core SDK initialized — Unified API ready.");
    Ok(())
}

// ==========================================================
// 🟦 High-level Developer API
// ==========================================================

/// Simple, frictionless entrypoint for Night Core open-core.
///
/// This is the API that Rust, Python, and TypeScript bindings
/// should expose to most developers.
#[derive(Clone, Debug, Default)]
pub struct NightCore {
    default_backend: Backend,
    proof_mode: bool,
}

impl NightCore {
    /// Create a new Night Core client with default settings.
    ///
    /// Defaults:
    ///   • backend: Wasmtime
    ///   • proof_mode: false
    pub fn new() -> Self {
        Self {
            default_backend: Backend::Wasmtime,
            proof_mode: false,
        }
    }

    /// Use a specific backend by default (Wasmtime / Firecracker).
    pub fn with_backend(mut self, backend: Backend) -> Self {
        self.default_backend = backend;
        self
    }

    /// Enable or disable proof mode (no effect yet, reserved for Pro).
    pub fn with_proof_mode(mut self, proof: bool) -> Self {
        self.proof_mode = proof;
        self
    }

    /// Sign a tenant directory's `module.wasm` with the given key.
    ///
    /// Wrapper over `sign_module_dir`.
    pub fn sign<P: AsRef<Path>, Q: AsRef<Path>>(
        &self,
        tenant_dir: P,
        key_path: Q,
    ) -> Result<SignedArtifacts> {
        sign_module_dir(tenant_dir.as_ref(), key_path.as_ref())
    }

    /// Verify a single module and return its SHA-256 hex string.
    ///
    /// Wrapper over `verify_module_detailed`, but only exposes the
    /// SHA-256 to keep the public API stable.
    pub fn verify<P: AsRef<Path>>(&self, wasm_path: P) -> Result<String> {
        let out = verify_module_detailed(wasm_path.as_ref().to_string_lossy().as_ref())?;
        Ok(out.sha256_hex)
    }

    /// Start building a run for a given module.
    ///
    /// You MUST set a tenant name before execute() for now.
    pub fn run<P: AsRef<Path>>(&self, wasm_path: P) -> RunBuilder {
        RunBuilder {
            module: wasm_path.as_ref().to_string_lossy().into_owned(),
            tenant: None,
            backend: self.default_backend,
            timeout_secs: None,
            proof_mode: self.proof_mode,
        }
    }
}

// ==========================================================
// 🏃 RunBuilder + RunResult
// ==========================================================

/// Result of a module execution.
#[derive(Clone, Debug)]
pub struct RunResult {
    /// Wall-clock duration reported by the underlying runner (ms).
    pub duration_ms: u128,
    // In future: exit_code, logs, proof hash, etc.
}

/// Builder for running a module with a specific backend.
#[derive(Clone, Debug)]
pub struct RunBuilder {
    pub(crate) module: String,
    pub(crate) tenant: Option<String>,
    pub(crate) backend: Backend,
    pub(crate) timeout_secs: Option<u64>,
    pub(crate) proof_mode: bool,
}

impl RunBuilder {
    /// Set the logical tenant name used for logging/proof.
    pub fn tenant(mut self, name: &str) -> Self {
        self.tenant = Some(name.to_string());
        self
    }

    /// Override backend (Wasmtime / Firecracker).
    pub fn backend(mut self, backend: Backend) -> Self {
        self.backend = backend;
        self
    }

    /// Set execution timeout in seconds (used mainly for Firecracker).
    pub fn timeout(mut self, secs: u64) -> Self {
        self.timeout_secs = Some(secs);
        self
    }

    /// Enable proof mode for this run (no-op for now, reserved for Pro).
    pub fn proof_mode(mut self, enabled: bool) -> Self {
        self.proof_mode = enabled;
        self
    }

    /// Execute the module with the configured backend and settings.
    pub fn execute(self) -> Result<RunResult> {
        let tenant = self
            .tenant
            .as_deref()
            .ok_or_else(|| anyhow!("tenant name is required; call .tenant(\"name\") before execute()"))?;

        // For Firecracker we may eventually want to pass timeout & proof_mode
        // into the underlying SDK logic; for now we just reuse the existing
        // runner API to avoid breaking anything.
        let inner = run_tenant_with_backend(&self.module, tenant, self.backend)?;

        Ok(RunResult {
            duration_ms: inner.duration_ms,
        })
    }
}

// ==========================================================
// 🟧 Pro Extension Surface (NightCorePro)
// ==========================================================

/// Pro-only extension surface.
///
/// For now this is a thin wrapper which can later be wired
/// to AUFS, license verification, Guardian, etc., without
/// changing the public API shape.
#[derive(Clone, Debug)]
pub struct NightCorePro {
    license_key: Option<String>,
    proof_mode: bool,
}

impl NightCorePro {
    /// Create a Pro client in locked state (no license key yet).
    pub fn new() -> Self {
        Self {
            license_key: None,
            proof_mode: false,
        }
    }

    /// Create a Pro client with a pre-loaded license key.
    pub fn with_license<S: Into<String>>(key: S) -> Self {
        Self {
            license_key: Some(key.into()),
            proof_mode: false,
        }
    }

    /// Set or replace the license key (does NOT validate yet).
    pub fn set_license<S: Into<String>>(&mut self, key: S) {
        self.license_key = Some(key.into());
    }

    /// Enable proof mode for Pro operations.
    pub fn enable_proof_mode(&mut self, enabled: bool) {
        self.proof_mode = enabled;
    }

    /// Check if Pro is logically “unlocked”.
    pub fn is_unlocked(&self) -> bool {
        self.license_key.is_some()
    }

    /// Placeholder: verify AUFS manifests.
    ///
    /// For now this just errors if no license is present,
    /// and returns a TODO otherwise. You can later wire this
    /// to the actual AUFS verification logic.
    pub fn verify_aufs(&self) -> Result<()> {
        if self.license_key.is_none() {
            return Err(anyhow!(
                "Night Core Pro is locked. AUFS verification requires a Pro license."
            ));
        }

        // TODO: call into aufs::* APIs once they’re finalized.
        println!("🔐 Night Core Pro AUFS verification would run here (TODO).");
        Ok(())
    }
}
