const ENDPOINTS = [
  "http://127.0.0.1:47821/unchess-local/dom",
  "http://localhost:47821/unchess-local/dom",
];
const api = typeof browser !== "undefined" ? browser : chrome;

let nativePort = null;
function ensureNative() {
  if (nativePort) return nativePort;
  try {
    if (api.runtime && typeof api.runtime.connectNative === "function") {
      nativePort = api.runtime.connectNative("com.unchess.host");
      nativePort.onDisconnect.addListener(() => {
        nativePort = null;
      });
    }
  } catch (_) {
    nativePort = null;
  }
  return nativePort;
}

async function postDom(msg) {
  if (!msg || (msg.kind !== "dom_sync" && msg.kind !== "dom_diag")) return;
  const np = ensureNative();
  if (np) {
    try {
      np.postMessage(msg);
      return;
    } catch (_) {
      nativePort = null;
    }
  }
  const body = JSON.stringify(msg);
  for (const url of ENDPOINTS) {
    try {
      const res = await fetch(url, {
        method: "POST",
        headers: { "Content-Type": "text/plain" },
        body,
      });
      if (res.ok) return;
    } catch (_) {}
  }
}

api.runtime.onConnect.addListener((port) => {
  if (port.name !== "unchess") return;
  port.onMessage.addListener((msg) => {
    postDom(msg);
  });
});

api.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (!msg || (msg.kind !== "dom_sync" && msg.kind !== "dom_diag")) return false;
  postDom(msg).then(() => sendResponse({ ok: true })).catch(() => sendResponse({ ok: false }));
  return true;
});
