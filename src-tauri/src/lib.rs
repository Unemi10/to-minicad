// Rust-kant van de Sonoran Radio-koppeling (zie sonoran.rs) en het losse
// kaartvenster (zie kaart.rs)
mod kaart;
mod sonoran;
mod venster;

#[allow(unused_imports)]
use tauri::Manager;

// Zet de algemene invulhulp van WebView2 uit ("Opgeslagen informatie" onder
// invoervelden zoals postcode). Wordt voor elk venster uitgevoerd, dus ook
// voor het losse kaartvenster.
#[cfg(windows)]
fn invulhulp_uit(webview: &tauri::Webview) {
  let _ = webview.with_webview(|wv| unsafe {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings4;
    use windows::core::Interface;
    if let Ok(core) = wv.controller().CoreWebView2() {
      if let Ok(instellingen) = core.Settings() {
        if let Ok(s4) = instellingen.cast::<ICoreWebView2Settings4>() {
          let _ = s4.SetIsGeneralAutofillEnabled(false);
          let _ = s4.SetIsPasswordAutosaveEnabled(false);
        }
      }
    }
  });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .on_page_load(|_webview, _payload| {
      #[cfg(windows)]
      invulhulp_uit(_webview);
    })
    // Maakt de commando's beschikbaar voor index.html:
    //  - sonoran_proxy_get  (via de Cloudflare Worker, zonder sleutel in de app)
    //  - open_kaart         (los kaartvenster, zie kaart.rs)
    //  - altijd_boven_status / zet_altijd_boven  (knop "Altijd bovenaan", zie venster.rs)
    // Komen er later meer commando's bij, zet ze dan in dezelfde lijst.
    .invoke_handler(tauri::generate_handler![
      sonoran::sonoran_proxy_get,
      kaart::open_kaart,
      venster::altijd_boven_status,
      venster::zet_altijd_boven
    ])
    // Sluit je het hoofdvenster, dan sluit de hele app (ook het losse kaartvenster)
    .on_window_event(|venster, gebeurtenis| {
      if let tauri::WindowEvent::CloseRequested { .. } = gebeurtenis {
        if venster.label() == "main" {
          venster.app_handle().exit(0);
        }
      }
    })
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
