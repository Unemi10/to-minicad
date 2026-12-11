// =====================================================================
//  kaart.rs  —  opent de kaart als los venster naast de app (Tauri v2)
//
//  Wat doet dit?
//  Eén commando: "open_kaart". De knop ⧉ in de kaart (of de knop 🗺️ / de
//  sneltoets M terwijl het losse venster al open is) roept het aan.
//  - Bestaat het venster "kaart" al, dan wordt het naar voren gehaald.
//  - Anders wordt een nieuw venster gemaakt met de pagina kaart.html.
//
//  Het venster krijgt dezelfde "altijd bovenaan"-instelling als het hoofdvenster
//  (aan te passen met de knop "Altijd bovenaan" in het menu).
//
//  INSTALLATIE
//  1. Zet dit bestand in:  src-tauri/src/kaart.rs
//  2. Zet kaart.html en kaart.png (of kaart.jpg) naast index.html (de map die
//     je als frontend hebt ingesteld).
//  3. In src-tauri/src/lib.rs: zie het meegeleverde lib.rs
//       mod kaart;
//       .invoke_handler(tauri::generate_handler![sonoran::sonoran_proxy_get, kaart::open_kaart])
//  Daarna: nieuwe build maken.
// =====================================================================

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// Opent het kaartvenster, of haalt het naar voren als het al bestaat.
/// Dit commando is "async": een venster maken in een gewoon (sync) commando
/// kan op Windows de app laten vastlopen.
#[tauri::command]
pub async fn open_kaart(app: AppHandle) -> Result<(), String> {
    if let Some(venster) = app.get_webview_window("kaart") {
        let _ = venster.unminimize();
        let _ = venster.show();
        venster.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }

    // Het kaartvenster volgt de instelling "altijd bovenaan" van het hoofdvenster
    let boven = app
        .get_webview_window("main")
        .and_then(|w| w.is_always_on_top().ok())
        .unwrap_or(true);

    WebviewWindowBuilder::new(&app, "kaart", WebviewUrl::App("kaart.html".into()))
        .title("TO-MINICAD - Kaart")
        .inner_size(900.0, 900.0)
        .min_inner_size(400.0, 300.0)
        .always_on_top(boven)
        .build()
        .map_err(|e| e.to_string())?;

    Ok(())
}
