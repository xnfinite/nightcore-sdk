use neon::prelude::*;
use nightcore_sdk::{verify_module_detailed, run_tenant_with_backend, Backend};

fn js_verify_module(mut cx: FunctionContext) -> JsResult<JsString> {
    let path = cx.argument::<JsString>(0)?.value(&mut cx);

    let info = match verify_module_detailed(&path) {
        Ok(v) => v,
        Err(e) => return cx.throw_error(format!("verify failed: {}", e)),
    };

    Ok(cx.string(info.sha256_hex))
}

fn js_run_tenant(mut cx: FunctionContext) -> JsResult<JsObject> {
    let module_path = cx.argument::<JsString>(0)?.value(&mut cx);
    let tenant = cx.argument::<JsString>(1)?.value(&mut cx);
    let backend_str = cx.argument::<JsString>(2)?.value(&mut cx);

    let backend = match backend_str.as_str() {
        "firecracker" => Backend::Firecracker,
        _ => Backend::Wasmtime,
    };

    let result = match run_tenant_with_backend(&module_path, &tenant, backend) {
        Ok(r) => r,
        Err(e) => return cx.throw_error(format!("run failed: {}", e)),
    };

    // Pre-create all JS values
    let js_tenant = cx.string(result.tenant);
    let js_backend = cx.string(result.backend);
    let js_success = cx.boolean(result.success);
    let js_duration = cx.number(result.duration_ms as f64);

    // Build object
    let obj = JsObject::new(&mut cx);
    obj.set(&mut cx, "tenant", js_tenant)?;
    obj.set(&mut cx, "backend", js_backend)?;
    obj.set(&mut cx, "success", js_success)?;
    obj.set(&mut cx, "duration_ms", js_duration)?;

    Ok(obj)
}
