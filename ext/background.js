const URLS = [
  "http://127.0.0.1:47821/unchess-local/dom",
  "http://localhost:47821/unchess-local/dom",
];
const api = typeof browser !== "undefined" ? browser : chrome;

let nat = null;
function getNat() {
  if (nat) return nat;
  try {
    if (api.runtime && typeof api.runtime.connectNative === "function") {
      nat = api.runtime.connectNative("com.unchess.host");
      nat.onDisconnect.addListener(() => { nat = null; });
    }
  } catch (_) {
    nat = null;
  }
  return nat;
}

async function relay(msg) {
  if (!msg || (msg.kind !== "dom_sync" && msg.kind !== "dom_diag" && msg.kind !== "tab_hidden")) return;
  const n = getNat();
  if (n) {
    try {
      n.postMessage(msg);
      return;
    } catch (_) {
      nat = null;
    }
  }
  const body = JSON.stringify(msg);
  for (const u of URLS) {
    try {
      const r = await fetch(u, { method: "POST", headers: { "Content-Type": "text/plain" }, body });
      if (r.ok) return;
    } catch (_) {}
  }
}

api.runtime.onConnect.addListener((port) => {
  if (port.name !== "unchess") return;
  port.onMessage.addListener((msg) => { relay(msg); });
});

api.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (!msg || (msg.kind !== "dom_sync" && msg.kind !== "dom_diag" && msg.kind !== "tab_hidden")) return false;
  relay(msg).then(() => sendResponse({ ok: true })).catch(() => sendResponse({ ok: false }));
  return true;
});
