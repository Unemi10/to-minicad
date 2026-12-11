/* SW.JS — service worker voor TO-MINICAD als installeerbare webbrowser-app (PWA).
   Twee dingen regelt dit bestand:
   1. Samen met manifest.json laat dit de browser "Installeren" tonen (Chrome/Edge:
      icoon rechts in de adresbalk, of menu > "TO-MINICAD installeren...").
   2. Het bewaart de hoofdbestanden in een lokale cache, zodat de app ook nog
      (deels) opent zonder internetverbinding. Dit is ENKEL een lokale cache per
      toestel — zie de uitleg eerder: niets wordt hierdoor gedeeld tussen gebruikers.

   Nieuwe versie van de app? Verhoog gewoon CACHE_NAAM (bv. "to-minicad-v2"),
   dan gooit de browser de oude cache vanzelf weg en haalt alles opnieuw op. */
const CACHE_NAAM = "to-minicad-v1";
const BESTANDEN = [
    "./",
    "./index.html",
    "./postcodes.js",
    "./kaart.html",
    "./kaart.jpg",
    "./manifest.json",
    "./icon-192.png",
    "./icon-512.png"
];

self.addEventListener("install", (e) => {

    self.skipWaiting();
    e.waitUntil(
        caches.open(CACHE_NAAM).then((cache) => cache.addAll(BESTANDEN).catch(() => {}))
    );
});

self.addEventListener("activate", (e) => {

    e.waitUntil(
        caches.keys().then((namen) =>
            Promise.all(namen.filter((n) => n !== CACHE_NAAM).map((n) => caches.delete(n)))
        )
    );
    self.clients.claim();
});

/* "Network first, cache als terugval": zo krijg je altijd de nieuwste versie
   als er internet is, en de laatst gekende versie als die er niet is. */
self.addEventListener("fetch", (e) => {

    if(e.request.method !== "GET") return;

    e.respondWith(
        fetch(e.request)
            .then((resp) => {

                const kopie = resp.clone();
                caches.open(CACHE_NAAM).then((cache) => cache.put(e.request, kopie)).catch(() => {});
                return resp;
            })
            .catch(() => caches.match(e.request))
    );
});
