#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod terminal;

#[tauri::command]
async fn load_hosts() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(config::load_hosts)
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn connect_host(host: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        if !config::load_hosts()?.contains(&host) {
            return Err(
                "This alias is no longer available. Reopen VerySSH to reload your hosts.".into(),
            );
        }

        terminal::connect(&host)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![load_hosts, connect_host])
        .on_page_load(|webview, page| {
            let window = webview.window();
            if matches!(page.event(), tauri::webview::PageLoadEvent::Finished)
                && !window.is_visible().unwrap_or(false)
            {
                if matches!(window.theme(), Ok(tauri::Theme::Dark)) {
                    // Match the page surface while the webview presents its first frame.
                    let dark = Some(tauri::webview::Color(15, 24, 34, 255));
                    let _ = window.set_background_color(dark);
                    let _ = webview.set_background_color(dark);
                }
                let _ = window.show();
                let _ = window.set_focus();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running VerySSH");
}
