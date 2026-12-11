// =====================================================================
//  venster.rs  —  "Altijd bovenaan" aan/uit zetten vanuit de app (Tauri v2)
//
//  Wat doet dit?
//  Twee commando's voor de knop "Altijd bovenaan" in het menu (Beheer):
//    altijd_boven_status  → staat het venster nu altijd bovenaan? (true/false)
//    zet_altijd_boven     → zet het aan of uit, voor alle vensters van de app
//                           (dus ook het losse kaartvenster)
//
//  INSTALLATIE
//  1. Zet dit bestand in:  src-tauri/src/venster.rs
//  2. In src-tauri/src/lib.rs: zie het meegeleverde lib.rs
//       mod venster;
//       .invoke_handler(tauri::generate_handler![
//         sonoran::sonoran_proxy_get,
//         kaart::open_kaart,
//         venster::altijd_boven_status,
//         venster::zet_altijd_boven
//       ])
//  Daarna: nieuwe build maken. Een aparte toestemming in capabilities is niet
//  nodig: dit zijn eigen commando's van de app.
// =====================================================================

use tauri::{AppHandle, Manager};

/// Staat het hoofdvenster nu altijd bovenaan?
#[tauri::command]
pub fn altijd_boven_status(app: AppHandle) -> Result<bool, String> {
    match app.get_webview_window("main") {
        Some(venster) => venster.is_always_on_top().map_err(|e| e.to_string()),
        None => Ok(false),
    }
}

/// Zet "altijd bovenaan" aan of uit voor alle vensters van de app.
#[tauri::command]
pub fn zet_altijd_boven(app: AppHandle, aan: bool) -> Result<bool, String> {
    for (_, venster) in app.webview_windows() {
        venster.set_always_on_top(aan).map_err(|e| e.to_string())?;
    }
    Ok(aan)
}
