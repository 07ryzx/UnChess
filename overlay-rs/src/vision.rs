// Standalone Vision AI chessboard & 12-class piece classifier.
// Uses zero DOM / zero browser extension: captures the screen via BitBlt
// (automatically excluding our WDA_EXCLUDEFROMCAPTURE windows), locates the 8x8
// board, classifies all 12 piece types via normalized 16x16 visual feature vectors
// + geometric silhouette analysis, and tracks legal moves (1-ply & 2-ply).

use std::ffi::c_void;
use std::ptr::null_mut;

use crate::engine::{Board, Color, Move, Piece, PieceType};
use crate::win32::*;

#[derive(Clone, Copy, Debug)]
pub struct BoardRect {
    pub x: i32,
    pub y: i32,
    pub cell: i32,
    pub light: [u8; 3],
    pub dark: [u8; 3],
}

pub struct ScreenFrame {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub bgra: Vec<u8>,
}

impl ScreenFrame {
    pub fn capture() -> Option<Self> {
        unsafe {
            let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if vw <= 0 || vh <= 0 {
                return None;
            }
            let screen = GetDC(null_mut());
            if screen.is_null() {
                return None;
            }
            let mem_dc = CreateCompatibleDC(screen);
            if mem_dc.is_null() {
                ReleaseDC(null_mut(), screen);
                return None;
            }
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: vw,
                    biHeight: -vh,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [0],
            };
            let mut bits: *mut c_void = null_mut();
            let dib = CreateDIBSection(screen, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if dib.is_null() || bits.is_null() {
                DeleteDC(mem_dc);
                ReleaseDC(null_mut(), screen);
                return None;
            }
            let old = SelectObject(mem_dc, dib);
            BitBlt(mem_dc, 0, 0, vw, vh, screen, vx, vy, SRCCOPY);
            let len = (vw as usize) * (vh as usize) * 4;
            let mut bgra = vec![0u8; len];
            std::ptr::copy_nonoverlapping(bits as *const u8, bgra.as_mut_ptr(), len);
            SelectObject(mem_dc, old);
            DeleteObject(dib);
            DeleteDC(mem_dc);
            ReleaseDC(null_mut(), screen);
            Some(Self { x: vx, y: vy, w: vw, h: vh, bgra })
        }
    }

    #[inline]
    pub fn rgb(&self, sx: i32, sy: i32) -> [u8; 3] {
        let lx = sx - self.x;
        let ly = sy - self.y;
        if lx < 0 || ly < 0 || lx >= self.w || ly >= self.h {
            return [0, 0, 0];
        }
        let i = ((ly as usize) * (self.w as usize) + (lx as usize)) * 4;
        [self.bgra[i + 2], self.bgra[i + 1], self.bgra[i]]
    }
}

#[inline]
fn rgb_dist(a: [u8; 3], b: [u8; 3]) -> i32 {
    (a[0] as i32 - b[0] as i32).abs()
        + (a[1] as i32 - b[1] as i32).abs()
        + (a[2] as i32 - b[2] as i32).abs()
}

fn verify_grid(f: &ScreenFrame, bx: i32, by: i32, cell: i32) -> Option<BoardRect> {
    if cell < 36 || cell > 180 {
        return None;
    }
    if bx < f.x || by < f.y || bx + cell * 8 > f.x + f.w || by + cell * 8 > f.y + f.h {
        return None;
    }
    let mut light_samples = Vec::with_capacity(32);
    let mut dark_samples = Vec::with_capacity(32);
    for r in 0..8 {
        for c in 0..8 {
            let px = bx + c * cell + (cell / 10).max(3);
            let py = by + r * cell + (cell / 10).max(3);
            let col = f.rgb(px, py);
            if (r + c) % 2 == 0 {
                light_samples.push(col);
            } else {
                dark_samples.push(col);
            }
        }
    }
    let med = |arr: &[[u8; 3]]| -> [u8; 3] {
        let mut r: Vec<u8> = arr.iter().map(|c| c[0]).collect();
        let mut g: Vec<u8> = arr.iter().map(|c| c[1]).collect();
        let mut b: Vec<u8> = arr.iter().map(|c| c[2]).collect();
        r.sort_unstable();
        g.sort_unstable();
        b.sort_unstable();
        let m = arr.len() / 2;
        [r[m], g[m], b[m]]
    };
    let light = med(&light_samples);
    let dark = med(&dark_samples);
    if rgb_dist(light, dark) < 42 {
        return None;
    }
    let mut ok = 0;
    for (i, &c) in light_samples.iter().enumerate() {
        let ly = c[0] > 165 && c[1] > 165 && c[2] < 130;
        let dy = dark_samples[i][0] > 165 && dark_samples[i][1] > 165 && dark_samples[i][2] < 130;
        if rgb_dist(c, light) < 34 || ly { ok += 1; }
        if rgb_dist(dark_samples[i], dark) < 34 || dy { ok += 1; }
    }
    if ok < 50 {
        return None;
    }
    Some(BoardRect { x: bx, y: by, cell, light, dark })
}

pub fn find_board(f: &ScreenFrame, cached: Option<BoardRect>) -> Option<BoardRect> {
    if let Some(b) = cached {
        if let Some(v) = verify_grid(f, b.x, b.y, b.cell) {
            return Some(v);
        }
    }
    let step_y = 8;
    for sy in (f.y + 40..f.y + f.h - 300).step_by(step_y) {
        let mut transitions = Vec::new();
        let mut prev = f.rgb(f.x, sy);
        let mut run_start = f.x;
        for sx in (f.x + 2..f.x + f.w).step_by(2) {
            let cur = f.rgb(sx, sy);
            if rgb_dist(cur, prev) > 35 {
                let run_len = sx - run_start;
                if (36..=165).contains(&run_len) {
                    transitions.push((run_start, run_len));
                }
                run_start = sx;
                prev = cur;
            }
        }
        if transitions.len() < 7 {
            continue;
        }
        for i in 0..=transitions.len().saturating_sub(7) {
            let c0 = transitions[i].1;
            let mut matched = 1;
            for j in 1..7 {
                if (transitions[i + j].1 - c0).abs() <= 4
                    && (transitions[i + j].0 - (transitions[i].0 + (j as i32) * c0)).abs() <= 6
                {
                    matched += 1;
                } else {
                    break;
                }
            }
            if matched >= 6 {
                let bx = transitions[i].0;
                let cell = c0;
                let ref_col = f.rgb(bx + 4, sy);
                let mut top_in_row = sy;
                while top_in_row > f.y && rgb_dist(f.rgb(bx + 4, top_in_row - 1), ref_col) < 30 {
                    top_in_row -= 1;
                }
                for row_idx in 0..8 {
                    let candidate_y = top_in_row - row_idx * cell;
                    if let Some(found) = verify_grid(f, bx, candidate_y, cell) {
                        return Some(found);
                    }
                }
            }
        }
    }
    None
}

#[derive(Clone)]
struct CellFeatures {
    color: Option<Color>,
    mask_16: [f32; 256], // 16x16 foreground silhouette mask
    height_frac: f32,
    top_w: f32,
    upper_w: f32,
    mid_w: f32,
    base_w: f32,
    asym: f32,
    fill: f32,
}

impl Default for CellFeatures {
    fn default() -> Self {
        Self {
            color: None,
            mask_16: [0.0; 256],
            height_frac: 0.0,
            top_w: 0.0,
            upper_w: 0.0,
            mid_w: 0.0,
            base_w: 0.0,
            asym: 0.0,
            fill: 0.0,
        }
    }
}

fn scan_cells(f: &ScreenFrame, b: &BoardRect) -> [CellFeatures; 64] {
    let mut out = std::array::from_fn(|_| CellFeatures::default());
    let margin = (b.cell as f32 * 0.10).round() as i32;
    let inner = (b.cell - margin * 2).max(16);

    for r in 0..8 {
        for c in 0..8 {
            let sx0 = b.x + c * b.cell + margin;
            let sy0 = b.y + r * b.cell + margin;
            let bg = if (r + c) % 2 == 0 { b.light } else { b.dark };

            let mut mask = [0.0f32; 256];
            let mut bright = 0;
            let mut dark = 0;
            let mut occ = 0;
            let mut min_y = 16i32;
            let mut max_y = -1i32;

            for gy in 0..16 {
                for gx in 0..16 {
                    let px = sx0 + (gx * inner) / 16 + (inner / 32);
                    let py = sy0 + (gy * inner) / 16 + (inner / 32);
                    let col = f.rgb(px, py);
                    let d = rgb_dist(col, bg);
                    let is_yellow = col[0] > 165 && col[1] > 165 && col[2] < 130 && d < 160;
                    if d > 40 && !is_yellow {
                        mask[gy as usize * 16 + gx as usize] = 1.0;
                        occ += 1;
                        if gy < min_y { min_y = gy; }
                        if gy > max_y { max_y = gy; }
                        let max_c = col[0].max(col[1]).max(col[2]) as i32;
                        let min_c = col[0].min(col[1]).min(col[2]) as i32;
                        let lum = (col[0] as i32 * 30 + col[1] as i32 * 59 + col[2] as i32 * 11) / 100;
                        let sat = max_c - min_c;
                        if lum > 175 && sat < 65 { bright += 1; }
                        else if lum < 95 { dark += 1; }
                    }
                }
            }

            let idx = (r * 8 + c) as usize;
            if (occ as f32 / 256.0) > 0.085 {
                let color = if bright > dark { Color::White } else { Color::Black };
                let row_sum = |y0: usize, y1: usize| -> f32 {
                    let mut s = 0.0;
                    for y in y0..y1 {
                        for x in 0..16 { s += mask[y * 16 + x]; }
                    }
                    s / ((y1 - y0) * 16) as f32
                };
                let mut asym_sum = 0.0f32;
                for y in 0..16 {
                    for x in 0..8 {
                        asym_sum += (mask[y * 16 + x] - mask[y * 16 + (15 - x)]).abs();
                    }
                }
                out[idx] = CellFeatures {
                    color: Some(color),
                    mask_16: mask,
                    height_frac: if max_y >= min_y { (max_y - min_y + 1) as f32 / 16.0 } else { 0.0 },
                    top_w: row_sum(0, 4),
                    upper_w: row_sum(4, 8),
                    mid_w: row_sum(8, 12),
                    base_w: row_sum(12, 16),
                    asym: asym_sum / 128.0,
                    fill: occ as f32 / 256.0,
                };
            }
        }
    }
    out
}

fn piece_idx(p: Piece) -> usize {
    let base = match p.color { Color::White => 0, Color::Black => 6 };
    let off = match p.kind {
        PieceType::Pawn => 0,
        PieceType::Knight => 1,
        PieceType::Bishop => 2,
        PieceType::Rook => 3,
        PieceType::Queen => 4,
        PieceType::King => 5,
    };
    base + off
}

fn classify_geometric(cf: &CellFeatures) -> PieceType {
    if cf.height_frac < 0.66 && cf.top_w < 0.14 && cf.base_w > 0.25 {
        return PieceType::Pawn;
    }
    if cf.asym > 0.18 {
        return PieceType::Knight;
    }
    if cf.top_w > 0.30 && cf.upper_w > 0.30 && cf.fill > 0.42 {
        return PieceType::Rook;
    }
    if cf.height_frac > 0.78 && cf.top_w > 0.22 {
        return if cf.fill > 0.40 { PieceType::Queen } else { PieceType::King };
    }
    if cf.top_w < 0.24 && cf.mid_w > cf.top_w {
        return PieceType::Bishop;
    }
    PieceType::Pawn
}

fn is_starting_occ(cells: &[CellFeatures; 64]) -> Option<Color> {
    let top_col = cells[0].color?;
    let bot_col = cells[56].color?;
    if top_col == bot_col {
        return None;
    }
    for c in 0..16 {
        if cells[c].color != Some(top_col) { return None; }
        if cells[48 + c].color != Some(bot_col) { return None; }
    }
    for c in 16..48 {
        if cells[c].color.is_some() { return None; }
    }
    Some(bot_col)
}

fn starting_board() -> Board {
    let mut b = Board::default();
    let back = [
        PieceType::Rook, PieceType::Knight, PieceType::Bishop, PieceType::Queen,
        PieceType::King, PieceType::Bishop, PieceType::Knight, PieceType::Rook,
    ];
    for f in 0..8 {
        b.sq[f] = Some(Piece { color: Color::White, kind: back[f] });
        b.sq[8 + f] = Some(Piece { color: Color::White, kind: PieceType::Pawn });
        b.sq[48 + f] = Some(Piece { color: Color::Black, kind: PieceType::Pawn });
        b.sq[56 + f] = Some(Piece { color: Color::Black, kind: back[f] });
    }
    b.turn = Color::White;
    b.castling = 15;
    b
}

fn screen_idx_to_sq(screen_idx: usize, flipped: bool) -> u8 {
    let r = (screen_idx / 8) as u8;
    let c = (screen_idx % 8) as u8;
    let rank = if flipped { r } else { 7 - r };
    let file = if flipped { 7 - c } else { c };
    rank * 8 + file
}

pub fn sq_to_screen_center(sq: u8, b: &BoardRect, flipped: bool) -> (f64, f64) {
    let f = (sq % 8) as i32;
    let r = (sq / 8) as i32;
    let col = if flipped { 7 - f } else { f };
    let row = if flipped { r } else { 7 - r };
    let cx = b.x as f64 + (col as f64 + 0.5) * (b.cell as f64);
    let cy = b.y as f64 + (row as f64 + 0.5) * (b.cell as f64);
    (cx, cy)
}

pub struct VisionTracker {
    pub rect: Option<BoardRect>,
    pub board: Option<Board>,
    pub my_color: Color,
    pub last_move: Option<Move>,
    pub templates: [Option<[f32; 256]>; 12],
}

impl VisionTracker {
    pub fn new() -> Self {
        Self {
            rect: None,
            board: None,
            my_color: Color::White,
            last_move: None,
            templates: [None; 12],
        }
    }

    fn learn_templates(&mut self, cells: &[CellFeatures; 64], b: &Board, flipped: bool) {
        for i in 0..64 {
            let sq = screen_idx_to_sq(i, flipped) as usize;
            if let Some(p) = b.sq[sq] {
                if cells[i].color == Some(p.color) {
                    self.templates[piece_idx(p)] = Some(cells[i].mask_16);
                }
            }
        }
    }

    fn classify_cell(&self, cf: &CellFeatures, col: Color) -> PieceType {
        let mut best: Option<(PieceType, f32)> = None;
        for kind in [
            PieceType::Pawn, PieceType::Knight, PieceType::Bishop,
            PieceType::Rook, PieceType::Queen, PieceType::King,
        ] {
            let p = Piece { color: col, kind };
            if let Some(ref tmpl) = self.templates[piece_idx(p)] {
                let mut dist = 0.0f32;
                for k in 0..256 {
                    dist += (cf.mask_16[k] - tmpl[k]).abs();
                }
                if best.map(|(_, bd)| dist < bd).unwrap_or(true) {
                    best = Some((kind, dist));
                }
            }
        }
        if let Some((k, dist)) = best {
            if dist < 64.0 {
                return k;
            }
        }
        classify_geometric(cf)
    }

    fn build_from_vision(&self, cells: &[CellFeatures; 64], flipped: bool, turn: Color) -> Board {
        let mut b = Board::default();
        for i in 0..64 {
            if let Some(col) = cells[i].color {
                let sq = screen_idx_to_sq(i, flipped) as usize;
                let kind = self.classify_cell(&cells[i], col);
                b.sq[sq] = Some(Piece { color: col, kind });
            }
        }
        b.turn = turn;
        b.infer_castling();
        b
    }

    pub fn update(&mut self) -> Option<(BoardRect, Board, Color, Option<Move>, bool)> {
        let frame = ScreenFrame::capture()?;
        let rect = find_board(&frame, self.rect)?;
        self.rect = Some(rect);

        let cells = scan_cells(&frame, &rect);

        if let Some(bot_color) = is_starting_occ(&cells) {
            self.my_color = bot_color;
            let b = starting_board();
            let flipped = self.my_color == Color::Black;
            self.learn_templates(&cells, &b, flipped);
            let changed = self.board.as_ref().map(|prev| prev.sq != b.sq).unwrap_or(true);
            self.board = Some(b.clone());
            self.last_move = None;
            return Some((rect, b, self.my_color, None, changed));
        }

        let flipped = self.my_color == Color::Black;
        if let Some(ref prev) = self.board {
            let mut same = true;
            for i in 0..64 {
                let sq = screen_idx_to_sq(i, flipped) as usize;
                if prev.sq[sq].map(|p| p.color) != cells[i].color {
                    same = false;
                    break;
                }
            }
            if same {
                return Some((rect, prev.clone(), self.my_color, None, false));
            }

            // 1-ply match
            for mv in prev.legal_moves() {
                let cand = prev.make_move(mv);
                let mut ok = true;
                for i in 0..64 {
                    let sq = screen_idx_to_sq(i, flipped) as usize;
                    if cand.sq[sq].map(|p| p.color) != cells[i].color {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    self.learn_templates(&cells, &cand, flipped);
                    self.board = Some(cand.clone());
                    self.last_move = Some(mv);
                    return Some((rect, cand, self.my_color, Some(mv), true));
                }
            }

            // 2-ply match (instant bot reply)
            for mv1 in prev.legal_moves() {
                let mid = prev.make_move(mv1);
                for mv2 in mid.legal_moves() {
                    let cand = mid.make_move(mv2);
                    let mut ok = true;
                    for i in 0..64 {
                        let sq = screen_idx_to_sq(i, flipped) as usize;
                        if cand.sq[sq].map(|p| p.color) != cells[i].color {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        self.learn_templates(&cells, &cand, flipped);
                        self.board = Some(cand.clone());
                        self.last_move = Some(mv2);
                        return Some((rect, cand, self.my_color, Some(mv2), true));
                    }
                }
            }

            // Opponent-turn 1-ply fallback
            let mut alt = prev.clone();
            alt.turn = alt.turn.flip();
            for mv in alt.legal_moves() {
                let cand = alt.make_move(mv);
                let mut ok = true;
                for i in 0..64 {
                    let sq = screen_idx_to_sq(i, flipped) as usize;
                    if cand.sq[sq].map(|p| p.color) != cells[i].color {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    self.learn_templates(&cells, &cand, flipped);
                    self.board = Some(cand.clone());
                    self.last_move = Some(mv);
                    return Some((rect, cand, self.my_color, Some(mv), true));
                }
            }

            // If board jumped >2 plies (e.g. game reset/navigation), re-sync via vision AI
            let resync = self.build_from_vision(&cells, flipped, self.my_color);
            self.board = Some(resync.clone());
            self.last_move = None;
            return Some((rect, resync, self.my_color, None, true));
        }

        // Initial mid-game detection via 16x16 vision classifier
        let mut w_bot = 0;
        let mut b_bot = 0;
        for i in 40..64 {
            match cells[i].color {
                Some(Color::White) => w_bot += 1,
                Some(Color::Black) => b_bot += 1,
                None => {}
            }
        }
        self.my_color = if b_bot > w_bot { Color::Black } else { Color::White };
        let flipped = self.my_color == Color::Black;
        let b = self.build_from_vision(&cells, flipped, self.my_color);
        self.board = Some(b.clone());
        Some((rect, b, self.my_color, None, true))
    }
}
