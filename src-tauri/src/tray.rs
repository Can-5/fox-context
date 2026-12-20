use tauri::Manager;

pub fn create_tray(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
  tauri::Builder::default()
    .setup(|app| {
      let _tray = tauri::tray::TrayIconBuilder::new()
        .icon(tauri::RawImage::from_rgba(
          include_bytes!("../icons/icon.png"),
          32,
          32,
        )?)
        .tooltip("FoxContext — local MCP bridge")
        .build(app)?;
      Ok(())
    })
    .expect("failed to create tray");
  Ok(())
}