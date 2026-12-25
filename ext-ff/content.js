(() => {
  "use strict";

  const PIECE_RE = /^([wb])([pnbrqk])$/;
  const SQ_RE = /^square-([1-8])([1-8])$/;
  const FILES = "abcdefgh";
  const api = typeof browser !== "undefined" ? browser : chrome;

  const HOST = location.hostname.toLowerCase();
  const SITE = HOST.includes("lichess.org")
    ? "Lichess"
    : HOST.includes("duolingo.com")
    ? "Duolingo"
    : "Chess.com";

  let port = null;
  let lastKey = "";
  let lastSent = 0;
  let lastPing = 0;
  let lastHref = location.href;
  let skipStreak = 0;
  let lastDuoGrid = null;
  let lastDuoTurn = null;
  let wasSyncingGame = false;
  let lastModCss = "";
  let observedEl = null;
  let boardObs = null;

  const MOD_SITE_KEY = SITE === "Lichess" ? "lichess" : SITE === "Duolingo" ? "duolingo" : "chess";

  function applyMods(mods) {
    if (!Array.isArray(mods)) return;
    const active = mods.filter((m) => {
      if (!m || !m.id) return false;
      const sites = String(m.sites || "").toLowerCase();
      return !sites || sites.includes(MOD_SITE_KEY);
    });
    const key = JSON.stringify(active);
    if (key === lastModCss) return;
    lastModCss = key;
    const prev = document.getElementById("unchess-mods-style");
    if (active.length === 0 && prev) prev.remove();
  }

  function ensurePort() {
    if (port) return port;
    try {
      port = api.runtime.connect({ name: "unchess" });
      port.onMessage.addListener((msg) => {
        if (msg && msg.kind === "mods_sync") applyMods(msg.mods);
      });
      port.onDisconnect.addListener(() => {
        try { void api.runtime.lastError; } catch (_) {}
        port = null;
      });
    } catch (_) {
      port = null;
    }
    return port;
  }

  function push(msg) {
    const p = ensurePort();
    if (p) {
      try {
        p.postMessage(msg);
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

  function resetNavState() {
    lastHref = location.href;
    lastKey = "";
    lastSent = 0;
    skipStreak = 0;
    if (boardObs) {
      try { boardObs.disconnect(); } catch (_) {}
      boardObs = null;
    }
    observedEl = null;
    if (port) {
      try { port.disconnect(); } catch (_) {}
      port = null;
    }
  }

  function pollMods() {
    const p = ensurePort();
    if (p) {
      try { p.postMessage({ kind: "get_mods" }); return; } catch (_) { port = null; }
    }
    try {
      api.runtime.sendMessage({ kind: "get_mods" }, (res) => {
        if (res && Array.isArray(res.mods)) applyMods(res.mods);
      });
    } catch (_) {}
  }

  function sqAlg(f, r) {
    return FILES[f - 1] + String(r);
  }

  function gridToFen(grid) {
    const rows = [];
    let count = 0;
    for (let r = 7; r >= 0; r--) {
      let line = "";
      let empty = 0;
      for (let f = 0; f < 8; f++) {
        const p = grid[r * 8 + f];
        if (!p) empty++;
        else {
          if (empty > 0) { line += empty; empty = 0; }
          line += p;
          count++;
        }
      }
      if (empty > 0) line += empty;
      rows.push(line);
    }
    return { placement: rows.join("/"), count };
  }

  function toScreenBox(rect) {
    const dpr = window.devicePixelRatio || 1;
    const vpX = typeof window.mozInnerScreenX === "number"
      ? window.mozInnerScreenX
      : window.screenX + Math.max(0, Math.round((window.outerWidth - window.innerWidth) / 2));
    const vpY = typeof window.mozInnerScreenY === "number"
      ? window.mozInnerScreenY
      : window.screenY + Math.max(0, window.outerHeight - window.innerHeight - Math.max(0, Math.round((window.outerWidth - window.innerWidth) / 2)));
    return {
      x: Math.round((vpX + rect.left) * dpr),
      y: Math.round((vpY + rect.top) * dpr),
      cell: Math.round((rect.width / 8) * dpr),
    };
  }

  function attachObserver(el) {
    if (!el || el === observedEl) return;
    if (boardObs) boardObs.disconnect();
    observedEl = el;
    boardObs = new MutationObserver(scheduleSync);
    boardObs.observe(el, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["class", "style"],
    });
  }

  /* ---------- Chess.com reader ---------- */
  function isChessComGamePage() {
    const p = location.pathname.toLowerCase();
    const norm = p.replace(/^\/[a-z]{2}(?=\/|$)/, "") || "/";
    if (norm === "/" || norm === "/play" || norm === "/play/" ||
        norm.startsWith("/home") || norm.startsWith("/member") || norm.startsWith("/settings") ||
        norm.startsWith("/stats") || norm.startsWith("/friends") || norm.startsWith("/club") ||
        norm.startsWith("/messages") || norm.startsWith("/news") || norm.startsWith("/events") ||
        norm.startsWith("/today") || norm.startsWith("/watch") || norm.startsWith("/players")) {
      return false;
    }
    return true;
  }

  function readChessCom() {
    if (!isChessComGamePage()) {
      if (wasSyncingGame) {
        wasSyncingGame = false;
        return { diag: { kind: "tab_hidden" } };
      }
      return { skip: true };
    }
    // Always pick the largest board container (avoids tiny decorative/sidebar .piece nodes)
    let board = null;
    let root = null;
    let pieces = [];
    let bestW = 0;
    const candidates = document.querySelectorAll("wc-chess-board, chess-board, .board");
    for (let i = 0; i < candidates.length; i++) {
      const el = candidates[i];
      const r = el.getBoundingClientRect();
      if (r.width < 260 || r.height < 260) continue;
      let sp = el.querySelectorAll(".piece");
      let rt = el;
      if (sp.length < 2 && el.shadowRoot) {
        sp = el.shadowRoot.querySelectorAll(".piece");
        rt = el.shadowRoot;
      }
      if (sp.length >= 2 && r.width > bestW) {
        bestW = r.width;
        board = el;
        root = rt;
        pieces = sp;
      }
    }
    if (!board) {
      const fb = document.querySelector("wc-chess-board, chess-board, .board");
      return { diag: { kind: "dom_diag", site: SITE, hasBoard: !!fb, piecesCount: 0 } };
    }
    attachObserver(board);
    const rect = board.getBoundingClientRect();
    // Skip brief mid-drag frames, but never stall forever
    if (skipStreak < 2 && root.querySelector(".dragging, .piece.dragging")) {
      return { skip: true };
    }
    const myColor = board.classList.contains("flipped") ? "b" : "w";
    const grid = new Array(64).fill(null);
    for (let i = 0; i < pieces.length; i++) {
      const cls = pieces[i].classList;
      let pc = null, f = 0, r = 0;
      for (let j = 0; j < cls.length; j++) {
        const pm = PIECE_RE.exec(cls[j]);
        if (pm) pc = pm[1] === "w" ? pm[2].toUpperCase() : pm[2];
        else {
          const sm = SQ_RE.exec(cls[j]);
          if (sm) { f = Number(sm[1]); r = Number(sm[2]); }
        }
      }
      if (pc && f >= 1 && f <= 8 && r >= 1 && r <= 8) grid[(r - 1) * 8 + (f - 1)] = pc;
    }
    const { placement, count } = gridToFen(grid);
    if (count < 2 || !placement.includes("K") || !placement.includes("k")) {
      return { diag: { kind: "dom_diag", site: SITE, hasBoard: true, piecesCount: count } };
    }

    let clockTurn = null;
    if (document.querySelector(".clock-bottom.clock-player-turn")) clockTurn = myColor;
    else if (document.querySelector(".clock-top.clock-player-turn")) clockTurn = myColor === "w" ? "b" : "w";

    let lmTurn = null, lastMove = null;
    const hls = root.querySelectorAll(".highlight");
    const hlSq = [];
    for (let i = 0; i < hls.length; i++) {
      const cls = hls[i].classList;
      for (let j = 0; j < cls.length; j++) {
        const sm = SQ_RE.exec(cls[j]);
        if (sm) {
          const f = Number(sm[1]), r = Number(sm[2]);
          hlSq.push({ f, r, p: grid[(r - 1) * 8 + (f - 1)] });
        }
      }
    }
    const occHl = hlSq.filter((s) => s.p !== null);
    const empHl = hlSq.filter((s) => s.p === null);
    if (occHl.length === 1 && empHl.length === 1) {
      lmTurn = occHl[0].p === occHl[0].p.toUpperCase() ? "b" : "w";
      lastMove = sqAlg(empHl[0].f, empHl[0].r) + sqAlg(occHl[0].f, occHl[0].r);
    }
    // Wait up to 2 polls if clock and last-move highlight momentarily disagree, then trust clock
    if (skipStreak < 2 && clockTurn && lmTurn && clockTurn !== lmTurn) {
      return { skip: true };
    }
    let turn = clockTurn || lmTurn;
    if (!turn) {
      const moves = document.querySelectorAll("wc-simple-move-list .node, .move-list-wrapper .node, .main-line-row .node");
      turn = moves.length > 0 ? (moves.length % 2 === 1 ? "b" : "w") : "w";
    }
    const box = toScreenBox(rect);
    return {
      sync: {
        kind: "dom_sync", site: SITE, fen: `${placement} ${turn} - - 0 1`,
        myColor, lastMove, coachBlocked: location.pathname.includes("/play/coach"), ...box,
      },
    };
  }

  /* ---------- Lichess.org reader ---------- */
  function parseTranslate(el, rect) {
    const t = el.style.transform || "";
    const m = /translate\(\s*([-\d.]+)(px|%)?\s*,\s*([-\d.]+)(px|%)?\s*\)/.exec(t);
    if (!m) {
      const er = el.getBoundingClientRect();
      return { cx: er.left - rect.left + er.width / 2, cy: er.top - rect.top + er.height / 2 };
    }
    const cell = rect.width / 8;
    const vx = m[2] === "%" ? (parseFloat(m[1]) / 100) * cell : parseFloat(m[1]);
    const vy = m[4] === "%" ? (parseFloat(m[3]) / 100) * cell : parseFloat(m[3]);
    return { cx: vx + cell / 2, cy: vy + cell / 2 };
  }

  function readLichess() {
    const board = document.querySelector("cg-board");
    if (!board) return { diag: { kind: "dom_diag", site: SITE, hasBoard: false, piecesCount: 0 } };
    attachObserver(board);
    const rect = board.getBoundingClientRect();
    if (rect.width < 260 || rect.height < 260) {
      return { diag: { kind: "dom_diag", site: SITE, hasBoard: true, piecesCount: 0 } };
    }
    // Hold previous settled position briefly during piece animations or dragging (max 1 poll for speed)
    if (skipStreak < 1 && board.querySelector("piece.dragging, piece.anim")) {
      return { skip: true };
    }
    const wrap = board.closest(".cg-wrap");
    const flipped = !!(wrap && wrap.classList.contains("orientation-black"));
    const myColor = flipped ? "b" : "w";
    const cell = rect.width / 8;
    const grid = new Array(64).fill(null);

    const kindMap = { pawn: "p", knight: "n", bishop: "b", rook: "r", queen: "q", king: "k" };
    const pieces = board.querySelectorAll("piece");
    for (let i = 0; i < pieces.length; i++) {
      const p = pieces[i];
      if (p.classList.contains("ghost") || p.classList.contains("dragging")) continue;
      const isW = p.classList.contains("white");
      const isB = p.classList.contains("black");
      if (!isW && !isB) continue;
      let k = null;
      for (const [name, ch] of Object.entries(kindMap)) {
        if (p.classList.contains(name)) { k = isW ? ch.toUpperCase() : ch; break; }
      }
      if (!k) continue;
      const { cx, cy } = parseTranslate(p, rect);
      // Verify piece is snapped to a square center (rejects brief mid-transition transforms)
      const offX = Math.abs(((cx - cell / 2) / cell) - Math.round((cx - cell / 2) / cell));
      const offY = Math.abs(((cy - cell / 2) / cell) - Math.round((cy - cell / 2) / cell));
      if (skipStreak < 1 && (offX > 0.18 || offY > 0.18)) {
        return { skip: true };
      }
      const col = Math.round((cx - cell / 2) / cell);
      const row = Math.round((cy - cell / 2) / cell);
      if (col < 0 || col > 7 || row < 0 || row > 7) continue;
      const f = flipped ? 7 - col : col;
      const r = flipped ? row : 7 - row;
      grid[r * 8 + f] = k;
    }

    const { placement, count } = gridToFen(grid);
    if (count < 2 || !placement.includes("K") || !placement.includes("k")) {
      return { diag: { kind: "dom_diag", site: SITE, hasBoard: true, piecesCount: count } };
    }

    let clockTurn = null;
    if (document.querySelector(".rclock-bottom.running")) clockTurn = myColor;
    else if (document.querySelector(".rclock-top.running")) clockTurn = myColor === "w" ? "b" : "w";

    let lmTurn = null, lastMove = null;
    const lmSq = [];
    const lms = board.querySelectorAll("square.last-move");
    for (let i = 0; i < lms.length; i++) {
      const { cx, cy } = parseTranslate(lms[i], rect);
      const col = Math.round((cx - cell / 2) / cell);
      const row = Math.round((cy - cell / 2) / cell);
      if (col < 0 || col > 7 || row < 0 || row > 7) continue;
      const f = flipped ? 7 - col : col;
      const r = flipped ? row : 7 - row;
      lmSq.push({ f: f + 1, r: r + 1, p: grid[r * 8 + f] });
    }
    const occ = lmSq.filter((s) => s.p !== null);
    const emp = lmSq.filter((s) => s.p === null);
    if (occ.length === 1 && emp.length === 1) {
      lmTurn = occ[0].p === occ[0].p.toUpperCase() ? "b" : "w";
      lastMove = sqAlg(emp[0].f, emp[0].r) + sqAlg(occ[0].f, occ[0].r);
    }
    // Wait at most 1 poll if clock and last-move square disagree, then trust clock
    if (skipStreak < 1 && clockTurn && lmTurn && clockTurn !== lmTurn) {
      return { skip: true };
    }
    let turn = clockTurn || lmTurn;
    if (!turn) {
      const plies = document.querySelectorAll(".rmoves kwdb, l4x kwdb, .tview2 > move").length;
      turn = plies > 0 ? (plies % 2 === 1 ? "b" : "w") : "w";
    }
    return {
      sync: { kind: "dom_sync", site: SITE, fen: `${placement} ${turn} - - 0 1`, myColor, lastMove, coachBlocked: false, ...toScreenBox(rect) },
    };
  }

  /* ---------- Duolingo Chess reader ---------- */
  function parseDuoPiece(label) {
    const s = (label || "").toLowerCase();
    const isW = s.includes("white");
    const isB = s.includes("black");
    if (!isW && !isB) return null;
    const kind = s.includes("pawn") ? "p"
      : s.includes("knight") ? "n"
      : s.includes("bishop") ? "b"
      : s.includes("rook") ? "r"
      : s.includes("queen") ? "q"
      : s.includes("king") ? "k"
      : null;
    if (!kind) return null;
    return isW ? kind.toUpperCase() : kind;
  }

  function readDuolingo() {
    const nodes = document.querySelectorAll('[aria-label*="white " i], [aria-label*="black " i], img[alt*="white " i], img[alt*="black " i]');
    const found = [];
    for (let i = 0; i < nodes.length; i++) {
      const el = nodes[i];
      const lbl = el.getAttribute("aria-label") || el.getAttribute("alt") || "";
      const pc = parseDuoPiece(lbl);
      if (!pc) continue;
      const r = el.getBoundingClientRect();
      if (r.width >= 18 && r.height >= 18) found.push({ pc, r, lbl });
    }
    if (found.length < 2) return { diag: { kind: "dom_diag", site: SITE, hasBoard: false, piecesCount: found.length } };

    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    for (const it of found) {
      if (it.r.left < minX) minX = it.r.left;
      if (it.r.top < minY) minY = it.r.top;
      if (it.r.right > maxX) maxX = it.r.right;
      if (it.r.bottom > maxY) maxY = it.r.bottom;
    }
    const estCell = Math.max(24, found[0].r.width);
    const boardSize = Math.max(maxX - minX, maxY - minY, estCell * 8);
    const rect = { left: minX, top: minY, width: boardSize, height: boardSize };
    const cell = boardSize / 8;

    let wBot = 0, bBot = 0;
    for (const it of found) {
      const ry = (it.r.top + it.r.height / 2 - minY) / boardSize;
      if (ry > 0.62) { if (it.pc === it.pc.toUpperCase()) wBot++; else bBot++; }
    }
    const flipped = bBot > wBot;
    const myColor = flipped ? "b" : "w";
    const grid = new Array(64).fill(null);

    for (const it of found) {
      const sqMatch = /\b([a-h])([1-8])\b/i.exec(it.lbl);
      if (sqMatch) {
        const f = FILES.indexOf(sqMatch[1].toLowerCase());
        const r = Number(sqMatch[2]) - 1;
        grid[r * 8 + f] = it.pc;
      } else {
        const col = Math.min(7, Math.max(0, Math.floor((it.r.left + it.r.width / 2 - minX) / cell)));
        const row = Math.min(7, Math.max(0, Math.floor((it.r.top + it.r.height / 2 - minY) / cell)));
        const f = flipped ? 7 - col : col;
        const r = flipped ? row : 7 - row;
        grid[r * 8 + f] = it.pc;
      }
    }
    const { placement, count } = gridToFen(grid);
    if (count < 2) return { diag: { kind: "dom_diag", site: SITE, hasBoard: true, piecesCount: count } };

    // Infer Duolingo turn & lastMove by diffing against the previous board state
    let turn = lastDuoTurn || myColor;
    let lastMove = null;
    if (lastDuoGrid && lastDuoGrid.length === 64) {
      const fromSq = [];
      const toSq = [];
      for (let idx = 0; idx < 64; idx++) {
        if (lastDuoGrid[idx] !== grid[idx]) {
          if (lastDuoGrid[idx] && !grid[idx]) fromSq.push(idx);
          else if (grid[idx]) toSq.push(idx);
        }
      }
      if (toSq.length >= 1) {
        const dest = toSq[0];
        const movedPc = grid[dest];
        if (movedPc) {
          turn = movedPc === movedPc.toUpperCase() ? "b" : "w";
          lastDuoTurn = turn;
        }
        if (fromSq.length >= 1) {
          const src = fromSq[0];
          lastMove = sqAlg((src % 8) + 1, Math.floor(src / 8) + 1) + sqAlg((dest % 8) + 1, Math.floor(dest / 8) + 1);
        }
      }
    }
    lastDuoGrid = grid.slice();
    return {
      sync: { kind: "dom_sync", site: SITE, fen: `${placement} ${turn} - - 0 1`, myColor, lastMove, coachBlocked: false, ...toScreenBox(rect) },
    };
  }

  function readState() {
    if (SITE === "Lichess") return readLichess();
    if (SITE === "Duolingo") return readDuolingo();
    return readChessCom();
  }

  function syncNow() {
    if (location.href !== lastHref) {
      resetNavState();
    }
    if (document.hidden) {
      // Never spam tab_hidden from background tabs (would hide the overlay for the active game tab)
      return;
    }
    const pingNow = Date.now();
    if (pingNow - lastPing > 500) {
      lastPing = pingNow;
      push({ kind: "tab_ping", site: SITE });
    }
    try {
      const res = readState();
      if (!res) return;
      if (res.skip) {
        skipStreak++;
        return;
      }
      skipStreak = 0;
      const now = Date.now();
      if (res.diag) {
        if (res.diag.kind === "tab_hidden" || now - lastSent > 800) {
          lastSent = now;
          push(res.diag);
        }
        return;
      }
      wasSyncingGame = true;
      const s = res.sync;
      const key = `${s.site}|${s.fen}|${s.myColor}|${s.x}|${s.y}|${s.cell}|${s.coachBlocked}`;
      if (key !== lastKey || now - lastSent > 700) {
        lastKey = key;
        lastSent = now;
        push(s);
      }
    } catch (_) {}
  }

  let pending = false;
  function scheduleSync() {
    if (pending) return;
    pending = true;
    setTimeout(() => {
      pending = false;
      syncNow();
    }, 22);
  }

  document.addEventListener("visibilitychange", () => {
    if (document.hidden) {
      lastKey = "";
      if (wasSyncingGame) {
        wasSyncingGame = false;
        push({ kind: "tab_hidden" });
      }
    } else {
      lastKey = "";
      lastSent = 0;
      syncNow();
      pollMods();
    }
  });
  window.addEventListener("focus", () => {
    lastKey = "";
    lastSent = 0;
    syncNow();
    pollMods();
  });
  window.addEventListener("pageshow", () => {
    resetNavState();
    syncNow();
    pollMods();
  });
  window.addEventListener("pagehide", () => {
    if (wasSyncingGame) {
      wasSyncingGame = false;
      push({ kind: "tab_hidden" });
    }
  });
  window.addEventListener("beforeunload", () => {
    if (wasSyncingGame) {
      wasSyncingGame = false;
      push({ kind: "tab_hidden" });
    }
  });

  let lastMoveSync = 0;
  document.addEventListener("pointermove", () => {
    const now = Date.now();
    if (!document.hidden && now - lastMoveSync > 1200) {
      lastMoveSync = now;
      syncNow();
    }
  }, { passive: true });

  window.addEventListener("load", () => {
    resetNavState();
    syncNow();
    pollMods();
  });
  setInterval(syncNow, 220);
  setInterval(pollMods, 2500);
  syncNow();
  pollMods();
})();
