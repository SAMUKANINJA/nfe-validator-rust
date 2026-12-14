//! Tauri shell. The window gets one command, `validate_xml`, which hands the text to
//! `nfe-core`. The app has no network, file system or shell permissions: the user picks a
//! file in the page itself and only its text crosses into Rust.

use nfe_core::Report;

/// Runs off the main thread (async) so a large file never freezes the window.
#[tauri::command]
async fn validate_xml(xml: String) -> Report {
    nfe_core::validate(&xml)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![validate_xml])
        .run(tauri::generate_context!())
        .expect("error while running NF-e Lens");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_validates_a_sample() {
        let xml = include_str!("../../samples/01-nfe-valid.xml");
        let report = tauri::async_runtime::block_on(validate_xml(xml.to_string()));
        assert!(report.valid);
        assert_eq!(report.summary.items, 3);
    }
}
