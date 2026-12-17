(() => {
  "use strict";

  const PIECE_RE = /^([wb])([pnbrqk])$/;
  const SQ_RE = /^square-([1-8])([1-8])$/;
  const FILES = "abcdefgh";
  const api = typeof browser !== "undefined" ? browser : chrome;

  let port = null;
  let lastKey = "";
  let lastSent = 0;

  function push(msg) {
    if (!port) {
      try {
        port = api.runtime.connect({ name: "unchess" });
        port.onDisconnect.addListener(() => { port = null; });
      } catch (_) {
        port = null;
      }
    }
    if (port) {
      try {
        port.postMessage(msg);
        return;
      } catch (_) {
        port = null;
      }
    }
    try {
      const r = api.runtime.sendMessage(msg);
      if (r && typeof r.catch === "function") r.catch(() => {});
    } catch (_) {}
  }

  function findBoardAndPieces() {
    let pieces = document.querySelectorAll(".piece");
    if (pieces.length >= 2) {
      const board = pieces[0].closest("wc-chess-board, chess-board, .board");
      if (board) return { board, pieces, root: board };
    }
    const hosts = document.querySelectorAll("wc-chess-board, chess-board");
    for (let i = 0; i < hosts.length; i++) {
      const h = hosts[i];
      if (h.shadowRoot) {
        const sp = h.shadowRoot.querySelectorAll(".piece");
        if (sp.length >= 2) return { board: h, pieces: sp, root: h.shadowRoot };
      }
    }
    const fallback = document.querySelector("wc-chess-board, chess-board, .board");
    return { board: fallback, pieces: [], root: fallback };
  }

  function sqAlg(f, r) {
    return FILES[f - 1] + String(r);
  }

  function readState() {
    const { board, pieces, root } = findBoardAndPieces();
    if (!board || pieces.length < 2) {
      return { diag: { kind: "dom_diag", hasBoard: !!board, piecesCount: pieces.length } };
    }
    const rect = board.getBoundingClientRect();
    if (rect.width < 100 || rect.height < 100) {
      return { diag: { kind: "dom_diag", hasBoard: true, piecesCount: pieces.length } };
    }

    const myColor = board.classList.contains("flipped") ? "b" : "w";
    const grid = new Array(64).fill(null);

    for (let i = 0; i < pieces.length; i++) {
      const cls = pieces[i].classList;
      let pc = null;
      let f = 0;
      let r = 0;
      for (let j = 0; j < cls.length; j++) {
        const c = cls[j];
        const pm = PIECE_RE.exec(c);
        if (pm) {
          pc = pm[1] === "w" ? pm[2].toUpperCase() : pm[2];
        } else {
          const sm = SQ_RE.exec(c);
          if (sm) {
            f = Number(sm[1]);
            r = Number(sm[2]);
          }
        }
      }
      if (pc && f >= 1 && f <= 8 && r >= 1 && r <= 8) {
        grid[(r - 1) * 8 + (f - 1)] = pc;
      }
    }

    const rows = [];
    let count = 0;
    for (let r = 7; r >= 0; r--) {
      let line = "";
      let empty = 0;
      for (let f = 0; f < 8; f++) {
        const p = grid[r * 8 + f];
        if (!p) {
          empty++;
        } else {
          if (empty > 0) { line += empty; empty = 0; }
          line += p;
          count++;
        }
      }
      if (empty > 0) line += empty;
      rows.push(line);
    }
    if (count < 2) {
      return { diag: { kind: "dom_diag", hasBoard: true, piecesCount: count } };
    }

    let turn = null;
    let lastMove = null;
    if (document.querySelector(".clock-bottom.clock-player-turn")) {
      turn = myColor;
    } else if (document.querySelector(".clock-top.clock-player-turn")) {
      turn = myColor === "w" ? "b" : "w";
    }

    const hls = root.querySelectorAll(".highlight");
    const hlSq = [];
    for (let i = 0; i < hls.length; i++) {
      const cls = hls[i].classList;
      for (let j = 0; j < cls.length; j++) {
        const sm = SQ_RE.exec(cls[j]);
        if (sm) {
          const f = Number(sm[1]);
          const r = Number(sm[2]);
          hlSq.push({ f, r, p: grid[(r - 1) * 8 + (f - 1)] });
        }
      }
    }
    const occHl = hlSq.filter((s) => s.p !== null);
    const empHl = hlSq.filter((s) => s.p === null);
    if (occHl.length === 1 && empHl.length === 1) {
      const movedW = occHl[0].p === occHl[0].p.toUpperCase();
      if (!turn) turn = movedW ? "b" : "w";
      lastMove = sqAlg(empHl[0].f, empHl[0].r) + sqAlg(occHl[0].f, occHl[0].r);
    }

    if (!turn) {
      const moves = document.querySelectorAll("wc-simple-move-list .node, .move-list .node, .main-line-row .node");
      turn = moves.length > 0 ? (moves.length % 2 === 1 ? "b" : "w") : "w";
    }

    const dpr = window.devicePixelRatio || 1;
    const vpX = typeof window.mozInnerScreenX === "number"
      ? window.mozInnerScreenX
      : window.screenX + Math.max(0, Math.round((window.outerWidth - window.innerWidth) / 2));
    const vpY = typeof window.mozInnerScreenY === "number"
      ? window.mozInnerScreenY
      : window.screenY + Math.max(0, window.outerHeight - window.innerHeight - Math.max(0, Math.round((window.outerWidth - window.innerWidth) / 2)));

    return {
      sync: {
        kind: "dom_sync",
        fen: `${rows.join("/")} ${turn} - - 0 1`,
        myColor,
        lastMove,
        coachBlocked: location.pathname.includes("/play/coach"),
        x: Math.round((vpX + rect.left) * dpr),
        y: Math.round((vpY + rect.top) * dpr),
        cell: Math.round((rect.width / 8) * dpr),
      },
    };
  }

  function syncNow() {
    try {
      const res = readState();
      const now = Date.now();
      if (res.diag) {
        if (now - lastSent > 1200) {
          lastSent = now;
          push(res.diag);
        }
        return;
      }
      const s = res.sync;
      const key = `${s.fen}|${s.myColor}|${s.x}|${s.y}|${s.cell}|${s.coachBlocked}`;
      if (key !== lastKey || now - lastSent > 1200) {
        lastKey = key;
        lastSent = now;
        push(s);
      }
    } catch (_) {}
  }

  let rafPending = false;
  function scheduleSync() {
    if (rafPending) return;
    rafPending = true;
    setTimeout(() => {
      rafPending = false;
      syncNow();
    }, 20);
  }

  const obs = new MutationObserver(scheduleSync);
  obs.observe(document.documentElement, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["class"],
  });

  setInterval(syncNow, 400);
  syncNow();
})();
