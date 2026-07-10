// kipux service worker — shell caching + offline transaction queue (SDD §12).
const CACHE = "kipux-v1";
const ASSETS = [
  "/login",
  "/manifest.json",
  "/assets/app.css?v=6",
  "/assets/htmx.min.js",
  "/assets/htmx-ext-sse.js",
  "/assets/alpine.min.js",
  "/assets/app.js?v=6",
  "/assets/pwa.js",
  "/assets/icon-192.png",
  "/assets/icon-512.png",
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      .then((c) => c.addAll(ASSETS).catch(() => {}))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

// --- IndexedDB offline queue (shared with pwa.js) ---
function idb() {
  return new Promise((res, rej) => {
    const r = indexedDB.open("kipux-pwa", 1);
    r.onupgradeneeded = () =>
      r.result.createObjectStore("queue", { keyPath: "id", autoIncrement: true });
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  });
}
async function enqueue(item) {
  const db = await idb();
  await new Promise((res, rej) => {
    const tx = db.transaction("queue", "readwrite");
    tx.objectStore("queue").add(item);
    tx.oncomplete = res;
    tx.onerror = () => rej(tx.error);
  });
}

const OFFLINE_MODAL =
  '<div data-modal="1" onclick="this.remove()" style="position:fixed;inset:0;background:rgba(0,0,0,0.6);backdrop-filter:blur(4px);display:grid;place-items:center;z-index:40;padding:30px">' +
  '<div onclick="event.stopPropagation()" class="card" style="width:360px;padding:24px;background:var(--surface-1);text-align:center">' +
  '<div style="font-size:30px;margin-bottom:8px">📴</div>' +
  '<div style="font-size:15px;font-weight:600">Guardado sin conexión</div>' +
  '<div style="color:var(--tx-1);font-size:12.5px;margin-top:8px;line-height:1.5">Tu transacción se registrará automáticamente cuando vuelva la conexión.</div>' +
  "<button onclick=\"this.closest('[data-modal]').remove()\" class=\"btn btn-white\" style=\"margin-top:16px;width:100%\">Entendido</button>" +
  "</div></div>";

self.addEventListener("fetch", (event) => {
  const req = event.request;
  const url = new URL(req.url);

  // Creating a transaction offline → queue it, confirm to the user.
  if (req.method === "POST" && url.pathname === "/transactions") {
    event.respondWith(
      (async () => {
        try {
          return await fetch(req.clone());
        } catch (e) {
          const body = await req.clone().text();
          await enqueue({ url: url.pathname, body, ts: Date.now() });
          return new Response(OFFLINE_MODAL, {
            headers: { "Content-Type": "text/html; charset=utf-8" },
          });
        }
      })()
    );
    return;
  }

  if (req.method !== "GET") return;

  // Page navigations: network-first, fall back to cache (offline shell).
  if (req.mode === "navigate") {
    event.respondWith(
      (async () => {
        try {
          const res = await fetch(req);
          const cache = await caches.open(CACHE);
          cache.put(req, res.clone());
          return res;
        } catch (e) {
          return (await caches.match(req)) || (await caches.match("/login")) || Response.error();
        }
      })()
    );
    return;
  }

  // Static assets: cache-first.
  event.respondWith(caches.match(req).then((c) => c || fetch(req)));
});
