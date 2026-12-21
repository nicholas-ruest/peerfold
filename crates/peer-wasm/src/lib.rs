#![forbid(unsafe_code)]
use wasm_bindgen::prelude::*;
#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn demo_packet() -> String {
    peer_app::demo_packet()
}
#[wasm_bindgen]
pub fn plan_compilation(input: &str) -> Result<String, JsValue> {
    let result = peer_app::plan(input).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn record_finding(plan: &str, peer_id: &str) -> Result<String, JsValue> {
    peer_app::record_finding(plan, peer_id).map_err(|error| JsValue::from_str(&error))
}

#[wasm_bindgen]
pub fn restore_plan(plan: &str) -> Result<String, JsValue> {
    peer_app::restore_plan(plan).map_err(|error| JsValue::from_str(&error))
}
