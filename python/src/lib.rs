use ::nightcore_sdk::{
    verify_module_detailed,
    run_tenant_with_backend,
    Backend,
    sign_module_dir,
    SignedArtifacts,
};

use pyo3::prelude::*;
use pyo3::exceptions::PyRuntimeError;
use pyo3::wrap_pyfunction_bound;
use std::path::Path;

fn to_py_err(err: anyhow::Error) -> PyErr {
    PyRuntimeError::new_err(format!("{err:#}"))
}

#[pyfunction]
fn py_verify_module(path: &str) -> PyResult<String> {
    let res = verify_module_detailed(path).map_err(to_py_err)?;
    Ok(res.sha256_hex)
}

#[pyfunction]
fn py_sign_tenant(dir: &str, key_path: &str) -> PyResult<(String, String, String)> {
    let artifacts: SignedArtifacts =
        sign_module_dir(Path::new(dir), Path::new(key_path)).map_err(to_py_err)?;

    Ok((
        artifacts.signature_b64,
        artifacts.public_key_b64,
        artifacts.sha256_hex,
    ))
}

#[pyfunction]
fn py_run_tenant_wasmtime(module_path: &str, tenant_name: &str) -> PyResult<u128> {
    let result = run_tenant_with_backend(module_path, tenant_name, Backend::Wasmtime)
        .map_err(to_py_err)?;
    Ok(result.duration_ms)
}

#[pyfunction]
fn py_run_tenant_firecracker(module_path: &str, tenant_name: &str) -> PyResult<u128> {
    let result = run_tenant_with_backend(module_path, tenant_name, Backend::Firecracker)
        .map_err(to_py_err)?;
    Ok(result.duration_ms)
}

#[pymodule]
fn nightcore_sdk_py(py: Python<'_>, m: &Bound<PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction_bound!(py_verify_module, py)?)?;
    m.add_function(wrap_pyfunction_bound!(py_sign_tenant, py)?)?;
    m.add_function(wrap_pyfunction_bound!(py_run_tenant_wasmtime, py)?)?;
    m.add_function(wrap_pyfunction_bound!(py_run_tenant_firecracker, py)?)?;
    Ok(())
}
