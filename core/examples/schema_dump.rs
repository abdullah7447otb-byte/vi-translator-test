//! Prints the settings schema the desktop app's window is built from, and the default settings, as JSON
//! (for the UI's mock harness: tools/ui_mock).
fn main() {
    let schema = vi_translator_core::settings_schema::schema(vi_translator_core::phrases::Platform::Desktop);
    let cfg = serde_json::to_value(vi_translator_core::config::Config::default()).unwrap();
    println!("{}", serde_json::json!({ "schema": schema, "config": cfg }));
}
