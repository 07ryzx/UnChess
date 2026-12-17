const ENDPOINT = "http://127.0.0.1:47821/unchess-local/dom";
const api = typeof browser !== "undefined" ? browser : chrome;

api.runtime.onMessage.addListener((msg) => {
  if (!msg || msg.kind !== "dom_sync") return;
  fetch(ENDPOINT, {
    method: "POST",
    headers: { "Content-Type": "text/plain" },
    body: JSON.stringify(msg),
  }).catch(() => {});
});
