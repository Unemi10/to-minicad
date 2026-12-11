// =====================================================================
//  sonoran.rs  —  Rust-kant van de Sonoran Radio-koppeling (Tauri)
//
//  Wat doet dit?
//  De miniCAD (index.html) vraagt niet zelf om gegevens van het internet.
//  Dat gebeurt hier, in Rust (geen CORS-problemen). Er is één commando:
//
//    sonoran_proxy_get  → haalt de gebruikerslijst op bij jouw "tussenstap"
//                         (Cloudflare Worker, zie worker.js). In de app zit
//                         GEEN Sonoran-sleutel; die staat enkel in de Worker.
//
//  Het vroegere commando "sonoran_get" (rechtstreeks naar Sonoran met een
//  eigen API-key) is verwijderd: het is niet meer nodig en een sleutel hoort
//  niet in een app.
//
//  INSTALLATIE (Tauri v1 of v2)
//  1. Zet dit bestand in:  src-tauri/src/sonoran.rs
//
//  2. Cargo.toml  (in src-tauri/), onder [dependencies]:
//       reqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] }
//
//  3. In src-tauri/src/lib.rs (of main.rs bij v1):
//       mod sonoran;
//     en registreer het commando bij de bestaande builder:
//       .invoke_handler(tauri::generate_handler![sonoran::sonoran_proxy_get])
//
//  Daarna: nieuwe build maken.
// =====================================================================

use reqwest::Client;
use std::time::Duration;

/// Maakt een HTTP-client met een maximale wachttijd van 10 seconden,
/// zodat een trage of hangende aanvraag de app niet blokkeert.
fn client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())
}

/// Leest het antwoord en zet een foutstatus om naar "HTTP 401: ..." enz.
async fn lees_antwoord(antwoord: reqwest::Response) -> Result<String, String> {
    let status = antwoord.status();

    let tekst = antwoord
        .text()
        .await
        .map_err(|e| format!("Antwoord lezen mislukt: {}", e))?;

    if !status.is_success() {
        return Err(format!("HTTP {}: {}", status.as_u16(), tekst));
    }

    Ok(tekst)
}

/// Haalt de gebruikerslijst op bij jouw eigen Worker-adres. Er is geen
/// Sonoran-sleutel nodig; het (zwakke) token dient enkel om te voorkomen dat
/// zomaar iedereen het adres gebruikt.
#[tauri::command]
pub async fn sonoran_proxy_get(url: String, token: String) -> Result<String, String> {
    // Enkel beveiligde adressen toestaan.
    if !url.trim().starts_with("https://") {
        return Err("Alleen https-adressen zijn toegestaan".into());
    }

    let mut aanvraag = client()?
        .get(url.trim())
        .header("Accept", "application/json");

    if !token.trim().is_empty() {
        aanvraag = aanvraag.header("X-App-Token", token.trim());
    }

    let antwoord = aanvraag
        .send()
        .await
        .map_err(|e| format!("Geen verbinding met de tussenstap: {}", e))?;

    lees_antwoord(antwoord).await
}
