use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let server_handle = std::thread::spawn(|| {
    remote_mouse_server::spawn_server("0.0.0.0:8080");
  });

  tauri::Builder::default()
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }

      let _ = app.get_webview_window("main").unwrap().set_title("RemoteMouse Desktop");
      let _ = server_handle; // keep the handle alive for the app lifetime
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
