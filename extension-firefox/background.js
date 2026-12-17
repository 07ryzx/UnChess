const ENDPOINTS = [
  "http://127.0.0.1:47821/unchess-local/dom",
  "http://localhost:47821/unchess-local/dom",
];
const api = typeof browser !== "undefined" ? browser : chrome;

async function postDom(msg) {
  if (!msg || msg.kind !== "dom_sync") return;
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
  if (!msg || msg.kind !== "dom_sync") return false;
  postDom(msg).then(() => sendResponse({ ok: true })).catch(() => sendResponse({ ok: false }));
  return true;
});
