from nightcore_sdk_py import (
    py_verify_module,
    py_run_tenant_wasmtime,
    py_run_tenant_firecracker
)

MODULE = "/home/gabeg/dev/nightcore-worker/modules/tenantA-hello/module.wasm"
TENANT = "tenantA-hello"

print("=== Python SDK Test ===")

print("Verifying tenantA module...")
sha = py_verify_module(MODULE)
print("SHA256:", sha)

print("\nRunning tenantA with Wasmtime...")
dur = py_run_tenant_wasmtime(MODULE, TENANT)
print("Wasmtime duration (ms):", dur)

print("\nRunning tenantA with Firecracker...")
d2 = py_run_tenant_firecracker(MODULE, TENANT)
print("Firecracker duration (ms):", d2)

print("\nPython SDK Test Complete!")

