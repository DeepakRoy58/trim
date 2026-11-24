// events: stream of json lines for scripts.
pub fn emit(kind: &str, data: serde_json::Value) -> String {
    serde_json::json!({"kind": kind, "data": data}).to_string()
}
