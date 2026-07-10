// Registers the service worker and replays the offline transaction queue.
if ("serviceWorker" in navigator) {
  window.addEventListener("load", () => {
    navigator.serviceWorker.register("/sw.js").catch(() => {});
  });
}

function pwaIdb() {
  return new Promise((res, rej) => {
    const r = indexedDB.open("kipux-pwa", 1);
    r.onupgradeneeded = () =>
      r.result.createObjectStore("queue", { keyPath: "id", autoIncrement: true });
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  });
}

async function drainQueue() {
  if (!navigator.onLine) return;
  let db;
  try {
    db = await pwaIdb();
  } catch (e) {
    return;
  }
  const items = await new Promise((res) => {
    const tx = db.transaction("queue", "readonly");
    const rq = tx.objectStore("queue").getAll();
    rq.onsuccess = () => res(rq.result || []);
    rq.onerror = () => res([]);
  });

  let synced = 0;
  for (const it of items) {
    try {
      const r = await fetch(it.url, {
        method: "POST",
        headers: { "Content-Type": "application/x-www-form-urlencoded" },
        body: it.body,
      });
      if (r.ok || r.status === 200) {
        await new Promise((res) => {
          const tx = db.transaction("queue", "readwrite");
          tx.objectStore("queue").delete(it.id);
          tx.oncomplete = res;
          tx.onerror = res;
        });
        synced++;
      }
    } catch (e) {
      // still offline — try again later
    }
  }
  if (synced && location.pathname === "/transactions") location.reload();
}

window.addEventListener("online", drainQueue);
window.addEventListener("load", drainQueue);
