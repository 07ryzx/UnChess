(() => {
  "use strict";

  const PIECE_RE = /^([wb])([pnbrqk])$/;
  const SQ_RE = /^square-([1-8])([1-8])$/;
  const FILES = "abcdefgh";
  const api = typeof browser !== "undefined" ? browser : chrome;

  let lastPayload = "";
  let lastSentAt = 0;
  let port = null;

  function ensurePort() {
    if (port) return port;
    try {
      port = api.runtime.connect({ name: "unchess" });
      port.onDisconnect.addListener(() => {
        port = null;
      });
    } catch (_) {
      port = null;
    }
    return port;
  }

  function pushState(state) {
    const p = ensurePort();
    if (p) {
      try {
        p.postMessage(state);
        return;
      } catch (_) {
        port = null;
      }
    }
    try {
      const res = api.runtime.sendMessage(state);
      if (res && typeof res.catch === "function") res.catch(() => {});
    } catch (_) {}
  }

  function sqToAlgebraic(f, r) {
    return FILES[f - 1] + String(r);
  }

  function getPieces(el) {
    if (!el) return [];
    let p = el.querySelectorAll(".piece");
    if (p.length > 0) return p;
    if (el.shadowRoot) {
      p = el.shadowRoot.querySelectorAll(".piece");
      if (p.length > 0) return p;
    }
    const inner = el.querySelector("wc-chess-board, chess-board");
    if (inner && inner.shadowRoot) {
      p = inner.shadowRoot.querySelectorAll(".piece");
      if (p.length > 0) return p;
    }
    return [];
  }

  function findMainBoard() {
    const candidates = document.querySelectorAll("wc-chess-board, chess-board, .board");
    let bestWithPieces = null;
    let bestPieceArea = 0;
    let bestAny = null;
    let bestAnyArea = 0;
    for (let i = 0; i < candidates.length; i++) {
      const el = candidates[i];
      const r = el.getBoundingClientRect();
      if (r.width >= 120 && r.height >= 120) {
        const area = r.width * r.height;
        const pLen = getPieces(el).length;
        if (pLen >= 2 && area > bestPieceArea) {
          bestPieceArea = area;
          bestWithPieces = el;
        }
        if (area > bestAnyArea) {
          bestAnyArea = area;
          bestAny = el;
        }
      }
    }
    return bestWithPieces || bestAny;
  }

  function readBoard() {
    const coachBlocked = location.pathname.includes("/play/coach");
    const boardEl = findMainBoard();
    if (!boardEl) return null;

    const rect = boardEl.getBoundingClientRect();

    const myColor = boardEl.classList.contains("flipped") ? "b" : "w";
    const grid = new Array(64).fill(null);

    const pieces = getPieces(boardEl);
    const root = (boardEl.querySelectorAll(".piece").length > 0 || !boardEl.shadowRoot)
      ? boardEl
      : boardEl.shadowRoot;
    for (let i = 0; i < pieces.length; i++) {
      const cls = pieces[i].classList;
      let pChar = null;
      let f = 0;
      let r = 0;
      for (let j = 0; j < cls.length; j++) {
        const c = cls[j];
        const pm = PIECE_RE.exec(c);
        if (pm) {
          pChar = pm[1] === "w" ? pm[2].toUpperCase() : pm[2];
        } else {
          const sm = SQ_RE.exec(c);
          if (sm) {
            f = Number(sm[1]);
            r = Number(sm[2]);
          }
        }
      }
      if (pChar && f >= 1 && f <= 8 && r >= 1 && r <= 8) {
        grid[(r - 1) * 8 + (f - 1)] = pChar;
      }
    }

    let fenRows = [];
    let count = 0;
    for (let r = 7; r >= 0; r--) {
      let rowStr = "";
      let empty = 0;
      for (let f = 0; f < 8; f++) {
        const p = grid[r * 8 + f];
        if (!p) {
          empty++;
        } else {
          if (empty > 0) {
            rowStr += empty;
            empty = 0;
          }
          rowStr += p;
          count++;
        }
      }
      if (empty > 0) rowStr += empty;
      fenRows.push(rowStr);
    }
    if (count < 2) return null;

    // Infer turn & lastMove: prefer clocks first (100% authoritative), then 2-square highlight
    let turn = null;
    let lastMove = null;
    const botClockTurn = document.querySelector(".clock-bottom.clock-player-turn");
    const topClockTurn = document.querySelector(".clock-top.clock-player-turn");
    if (botClockTurn) {
      turn = myColor;
    } else if (topClockTurn) {
      turn = myColor === "w" ? "b" : "w";
    }

    const hls = root.querySelectorAll(".highlight");
    const hlSquares = [];
    for (let i = 0; i < hls.length; i++) {
      const cls = hls[i].classList;
      for (let j = 0; j < cls.length; j++) {
        const sm = SQ_RE.exec(cls[j]);
        if (sm) {
          const f = Number(sm[1]);
          const r = Number(sm[2]);
          hlSquares.push({ f, r, p: grid[(r - 1) * 8 + (f - 1)] });
        }
      }
    }

    const occupiedHl = hlSquares.filter((s) => s.p !== null);
    const emptyHl = hlSquares.filter((s) => s.p === null);
    // Only treat highlights as a completed move when there are 2 squares (1 empty origin + 1 occupied dest)
    if (occupiedHl.length === 1 && emptyHl.length === 1) {
      const movedIsWhite = occupiedHl[0].p === occupiedHl[0].p.toUpperCase();
      if (!turn) turn = movedIsWhite ? "b" : "w";
      lastMove = sqToAlgebraic(emptyHl[0].f, emptyHl[0].r) + sqToAlgebraic(occupiedHl[0].f, occupiedHl[0].r);
    }

    if (!turn) {
      const moves = document.querySelectorAll("wc-simple-move-list .node, .move-list .node, .main-line-row .node");
      if (moves.length > 0) {
        turn = moves.length % 2 === 1 ? "b" : "w";
      } else {
        turn = "w";
      }
    }

    const dpr = window.devicePixelRatio || 1;
    const vpX = typeof window.mozInnerScreenX === "number"
      ? window.mozInnerScreenX
      : window.screenX + Math.max(0, Math.round((window.outerWidth - window.innerWidth) / 2));
    const vpY = typeof window.mozInnerScreenY === "number"
      ? window.mozInnerScreenY
      : window.screenY + Math.max(0, window.outerHeight - window.innerHeight - Math.max(0, Math.round((window.outerWidth - window.innerWidth) / 2)));
    const sx = (vpX + rect.left) * dpr;
    const sy = (vpY + rect.top) * dpr;
    const cell = (rect.width / 8) * dpr;

    return {
      kind: "dom_sync",
      fen: `${fenRows.join("/")} ${turn} - - 0 1`,
      myColor,
      lastMove,
      coachBlocked,
      x: Math.round(sx),
      y: Math.round(sy),
      cell: Math.round(cell),
    };
  }

  function tick() {
    try {
      const state = readBoard();
      const now = Date.now();
      if (!state) {
        if (now - lastSentAt > 1200) {
          lastSentAt = now;
          const b = findMainBoard();
          const pCount = getPieces(b).length;
          pushState({ kind: "dom_diag", hasBoard: !!b, piecesCount: pCount, path: location.pathname });
        }
        return;
      }
      const key = `${state.fen}|${state.myColor}|${state.x}|${state.y}|${state.cell}|${state.coachBlocked}`;
      if (key !== lastPayload || now - lastSentAt > 1200) {
        lastPayload = key;
        lastSentAt = now;
        pushState(state);
      }
    } catch (_) {}
  }

  setInterval(tick, 280);
})();
