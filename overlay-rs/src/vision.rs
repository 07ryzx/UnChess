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

#[inline]
fn lum(c: [u8; 3]) -> i32 {
    (c[0] as i32 * 30 + c[1] as i32 * 59 + c[2] as i32 * 11) / 100
}

fn verify_grid(f: &ScreenFrame, bx: i32, by: i32, cell: i32) -> Option<BoardRect> {
    if cell < 32 || cell > 220 {
        return None;
    }
    if bx < f.x || by < f.y || bx + cell * 8 > f.x + f.w || by + cell * 8 > f.y + f.h {
        return None;
    }
    let mut light_samples = Vec::with_capacity(64);
    let mut dark_samples = Vec::with_capacity(64);
    let mut grid_l = [[0u8; 3]; 64];
    for r in 0..8 {
        for c in 0..8 {
            let p1 = f.rgb(bx + c * cell + cell / 5, by + r * cell + cell / 6);
            let p2 = f.rgb(bx + c * cell + (cell * 4) / 5, by + r * cell + cell / 6);
            grid_l[(r * 8 + c) as usize] = p1;
            if (r + c) % 2 == 0 {
                light_samples.push(p1);
                light_samples.push(p2);
            } else {
                dark_samples.push(p1);
                dark_samples.push(p2);
            }
        }
    }
    let light = median_rgb(&light_samples);
    let dark = median_rgb(&dark_samples);
    if rgb_dist(light, dark) < 38 || lum(light) <= lum(dark) {
        return None;
    }
    let matches_sq = |col: [u8; 3], is_light: bool| -> bool {
        let target = if is_light { light } else { dark };
        rgb_dist(col, target) < 42 || is_yellow_hl(col)
    };
    let mut ok = 0;
    let mut top_ok = 0;
    let mut bot_ok = 0;
    let mut left_ok = 0;
    let mut right_ok = 0;
    for r in 0..8 {
        for c in 0..8 {
            let is_l = (r + c) % 2 == 0;
            let p1 = f.rgb(bx + c * cell + cell / 5, by + r * cell + cell / 6);
            let p2 = f.rgb(bx + c * cell + (cell * 4) / 5, by + r * cell + cell / 6);
            let m1 = matches_sq(p1, is_l);
            let m2 = matches_sq(p2, is_l);
            if m1 { ok += 1; }
            if m2 { ok += 1; }
            let hit = m1 || m2;
            if hit {
                if r == 0 { top_ok += 1; }
                if r == 7 { bot_ok += 1; }
                if c == 0 { left_ok += 1; }
                if c == 7 { right_ok += 1; }
            }
        }
    }
    if ok < 104 || top_ok < 6 || bot_ok < 6 || left_ok < 6 || right_ok < 6 {
        return None;
    }
    Some(BoardRect { x: bx, y: by, cell, light, dark })
}

fn refine_grid(f: &ScreenFrame, mut b: BoardRect) -> BoardRect {
    // Score alignment by measuring color contrast across internal square boundaries
    let score = |bx: i32, by: i32, cell: i32| -> i64 {
        if bx < f.x + 2 || by < f.y + 2 || bx + cell * 8 + 2 > f.x + f.w || by + cell * 8 + 2 > f.y + f.h {
            return -1;
        }
        let mut s: i64 = 0;
        for k in 1..8 {
            let x = bx + k * cell;
            for r in 0..8 {
                let y = by + r * cell + cell / 6;
                s += rgb_dist(f.rgb(x - 2, y), f.rgb(x + 2, y)) as i64;
            }
            let y = by + k * cell;
            for c in 0..8 {
                let x2 = bx + c * cell + cell / 6;
                s += rgb_dist(f.rgb(x2, y - 2), f.rgb(x2, y + 2)) as i64;
            }
        }
        s
    };
    let mut best_s = score(b.x, b.y, b.cell);
    for dc in -2..=2 {
        for dx in -4..=4 {
            for dy in -4..=4 {
                let nc = b.cell + dc;
                let nx = b.x + dx;
                let ny = b.y + dy;
                let sc = score(nx, ny, nc);
                if sc > best_s {
                    if let Some(v) = verify_grid(f, nx, ny, nc) {
                        best_s = sc;
                        b = v;
                    }
                }
            }
        }
    }
    b
}

pub fn find_board(f: &ScreenFrame, cached: Option<BoardRect>) -> Option<BoardRect> {
    if let Some(b) = cached {
        if let Some(v) = verify_grid(f, b.x, b.y, b.cell) {
            return Some(v);
        }
    }
    let step_y = 6;
    let y_end = (f.y + f.h - 60).max(f.y + 21);
    for sy in (f.y + 20..y_end).step_by(step_y) {
        let mut transitions = Vec::new();
        let mut run_col = f.rgb(f.x, sy);
        let mut run_start = f.x;
        let mut diff_streak = 0;
        let mut next_start = f.x;
        for sx in (f.x + 2..f.x + f.w).step_by(2) {
            let cur = f.rgb(sx, sy);
            if rgb_dist(cur, run_col) > 34 {
                if diff_streak == 0 {
                    next_start = sx;
                }
                diff_streak += 1;
                if diff_streak >= 3 {
                    let run_len = next_start - run_start;
                    if (32..=200).contains(&run_len) {
                        transitions.push((run_start, run_len));
                    }
                    run_start = next_start;
                    run_col = cur;
                    diff_streak = 0;
                }
            } else {
                diff_streak = 0;
            }
        }
        if transitions.len() < 6 {
            continue;
        }
        for i in 0..=transitions.len().saturating_sub(6) {
            let c0 = transitions[i].1;
            let mut matched = 1;
            for j in 1..6 {
                if (transitions[i + j].1 - c0).abs() <= 5
                    && (transitions[i + j].0 - (transitions[i].0 + (j as i32) * c0)).abs() <= 8
                {
                    matched += 1;
                } else {
                    break;
                }
            }
            if matched >= 5 {
                let bx0 = transitions[i].0;
                let cell = c0;
                let ref_col = f.rgb(bx0 + cell / 4, sy);
                let mut top_in_row = sy;
                while top_in_row > f.y && rgb_dist(f.rgb(bx0 + cell / 4, top_in_row - 1), ref_col) < 34 {
                    top_in_row -= 1;
                }
                for col_shift in 0..=2 {
                    let bx = bx0 - col_shift * cell;
                    for row_idx in 0..8 {
                        let candidate_y = top_in_row - row_idx * cell;
                        if let Some(found) = verify_grid(f, bx, candidate_y, cell) {
                            return Some(refine_grid(f, found));
                        }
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
    highlighted: bool,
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
            highlighted: false,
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

#[inline]
fn is_yellow_hl(col: [u8; 3]) -> bool {
    col[0] > 160 && col[1] > 155 && col[2] < 125
}

fn median_rgb(samples: &[[u8; 3]]) -> [u8; 3] {
    let mut r: Vec<u8> = samples.iter().map(|c| c[0]).collect();
    let mut g: Vec<u8> = samples.iter().map(|c| c[1]).collect();
    let mut b: Vec<u8> = samples.iter().map(|c| c[2]).collect();
    r.sort_unstable();
    g.sort_unstable();
    b.sort_unstable();
    let m = samples.len() / 2;
    [r[m], g[m], b[m]]
}

fn scan_cells(f: &ScreenFrame, b: &BoardRect) -> [CellFeatures; 64] {
    let mut out = std::array::from_fn(|_| CellFeatures::default());
    let margin = (b.cell as f32 * 0.12).round() as i32;
    let inner = (b.cell - margin * 2).max(16);

    for r in 0..8 {
        for c in 0..8 {
            let cell_x = b.x + c * b.cell;
            let cell_y = b.y + r * b.cell;
            let sx0 = cell_x + margin;
            let sy0 = cell_y + margin;
            let bg = if (r + c) % 2 == 0 { b.light } else { b.dark };

            // Sample 5 points along the square's inner rim (past any border bevel, outside piece core)
            let ins = (b.cell / 10).max(5);
            let rim = [
                f.rgb(cell_x + ins, cell_y + ins),
                f.rgb(cell_x + b.cell / 2, cell_y + ins),
                f.rgb(cell_x + b.cell - ins, cell_y + ins),
                f.rgb(cell_x + ins, cell_y + b.cell / 2),
                f.rgb(cell_x + b.cell - ins, cell_y + b.cell / 2),
            ];
            let cell_bg = median_rgb(&rim);
            let hl = is_yellow_hl(rim[1]) || is_yellow_hl(rim[2]);

            let effective_bg = if hl { cell_bg } else { bg };

            let mut mask = [0.0f32; 256];
            let mut row_lum = [0i64; 256];
            let mut occ = 0;
            let mut core_occ = 0;

            for gy in 0..16 {
                for gx in 0..16 {
                    let px = sx0 + (gx * inner) / 16 + (inner / 32);
                    let py = sy0 + (gy * inner) / 16 + (inner / 32);
                    let col = f.rgb(px, py);
                    let d = rgb_dist(col, effective_bg);
                    let is_yellow = is_yellow_hl(col) && d < 160;
                    let lum_px = (col[0] as i64 * 30 + col[1] as i64 * 59 + col[2] as i64 * 11) / 100;
                    row_lum[gy as usize * 16 + gx as usize] = lum_px;
                    if d > 44 && !is_yellow {
                        mask[gy as usize * 16 + gx as usize] = 1.0;
                        occ += 1;
                        if (3..13).contains(&gx) && (3..14).contains(&gy) {
                            core_occ += 1;
                        }
                    }
                }
            }

            // Fill horizontal spans inside piece outline (fixes hollow White pieces on Light squares)
            let mut lum_sum: i64 = 0;
            let mut filled_occ = 0;
            let mut min_y = 16i32;
            let mut max_y = -1i32;
            for gy in 0..16 {
                let mut left = None;
                let mut right = None;
                for gx in 0..16 {
                    if mask[gy * 16 + gx] > 0.5 {
                        if left.is_none() { left = Some(gx); }
                        right = Some(gx);
                    }
                }
                if let (Some(l), Some(r)) = (left, right) {
                    if r > l && (r - l) <= 13 {
                        for gx in l..=r {
                            mask[gy * 16 + gx] = 1.0;
                        }
                    }
                }
                for gx in 0..16 {
                    if mask[gy * 16 + gx] > 0.5 {
                        filled_occ += 1;
                        lum_sum += row_lum[gy * 16 + gx];
                        if (gy as i32) < min_y { min_y = gy as i32; }
                        if (gy as i32) > max_y { max_y = gy as i32; }
                    }
                }
            }

            let idx = (r * 8 + c) as usize;
            let height_frac = if max_y >= min_y { (max_y - min_y + 1) as f32 / 16.0 } else { 0.0 };
            let row_sum = |y0: usize, y1: usize| -> f32 {
                let mut s = 0.0;
                for y in y0..y1 {
                    for x in 0..16 { s += mask[y * 16 + x]; }
                }
                s / ((y1 - y0) * 16) as f32
            };
            let base_w = row_sum(12, 16);
            // Ignore textured square noise & small centered legal-move dots
            if occ >= 24 && core_occ >= 10 && filled_occ >= 28 && height_frac >= 0.44 && base_w >= 0.07 {
                let avg_lum = lum_sum / (filled_occ as i64);
                let color = if avg_lum >= 145 { Color::White } else { Color::Black };
                let mut asym_sum = 0.0f32;
                for y in 0..16 {
                    for x in 0..8 {
                        asym_sum += (mask[y * 16 + x] - mask[y * 16 + (15 - x)]).abs();
                    }
                }
                out[idx] = CellFeatures {
                    color: Some(color),
                    highlighted: hl,
                    mask_16: mask,
                    height_frac,
                    top_w: row_sum(0, 4),
                    upper_w: row_sum(4, 8),
                    mid_w: row_sum(8, 12),
                    base_w,
                    asym: asym_sum / 128.0,
                    fill: filled_occ as f32 / 256.0,
                };
            } else {
                out[idx].highlighted = hl;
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
    if cf.top_w >= 0.36 && cf.upper_w >= 0.40 && cf.fill >= 0.46 && (cf.upper_w - cf.top_w).abs() < 0.18 {
        return PieceType::Rook;
    }
    if cf.mid_w <= 0.44 && cf.fill <= 0.44 && cf.top_w < 0.34 && cf.asym <= 0.22 {
        return PieceType::Pawn;
    }
    if cf.asym > 0.19 {
        return PieceType::Knight;
    }
    if cf.height_frac >= 0.78 && cf.upper_w >= 0.60 && cf.fill >= 0.60 {
        return PieceType::Queen;
    }
    if cf.top_w < 0.36 && cf.mid_w >= 0.46 && cf.fill >= 0.45 {
        return PieceType::Bishop;
    }
    if cf.height_frac >= 0.78 && cf.top_w > 0.24 {
        return if cf.fill >= 0.60 { PieceType::Queen } else { PieceType::King };
    }
    PieceType::Pawn
}

fn is_starting_occ(cells: &[CellFeatures; 64]) -> Option<Color> {
    let mut top_w = 0;
    let mut top_b = 0;
    let mut bot_w = 0;
    let mut bot_b = 0;
    let mut mid_occ = 0;
    for c in 0..16 {
        match cells[c].color {
            Some(Color::White) => top_w += 1,
            Some(Color::Black) => top_b += 1,
            None => {}
        }
        match cells[48 + c].color {
            Some(Color::White) => bot_w += 1,
            Some(Color::Black) => bot_b += 1,
            None => {}
        }
    }
    for c in 16..48 {
        if cells[c].color.is_some() {
            mid_occ += 1;
        }
    }
    if mid_occ > 1 {
        return None;
    }
    let top_col = if top_w >= 14 { Color::White } else if top_b >= 14 { Color::Black } else { return None; };
    let bot_col = if bot_w >= 14 { Color::White } else if bot_b >= 14 { Color::Black } else { return None; };
    if top_col == bot_col {
        return None;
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

fn detect_turn_from_highlight(cells: &[CellFeatures; 64]) -> Option<Color> {
    let mut moved_color: Option<Color> = None;
    for cell in cells.iter() {
        if cell.highlighted {
            if let Some(c) = cell.color {
                match moved_color {
                    None => moved_color = Some(c),
                    Some(prev) if prev != c => return None,
                    _ => {}
                }
            }
        }
    }
    moved_color.map(|c| c.flip())
}

pub struct VisionTracker {
    pub rect: Option<BoardRect>,
    pub board: Option<Board>,
    pub my_color: Color,
    pub last_move: Option<Move>,
    pub templates: [Option<[f32; 256]>; 12],
    unmatched_frames: u8,
}

impl VisionTracker {
    pub fn new() -> Self {
        Self {
            rect: None,
            board: None,
            my_color: Color::White,
            last_move: None,
            templates: [None; 12],
            unmatched_frames: 0,
        }
    }

    fn learn_templates(&mut self, cells: &[CellFeatures; 64], b: &Board, flipped: bool) {
        for i in 0..64 {
            let sq = screen_idx_to_sq(i, flipped) as usize;
            if let Some(p) = b.sq[sq] {
                if cells[i].color == Some(p.color) {
                    let idx = piece_idx(p);
                    if !cells[i].highlighted || self.templates[idx].is_none() {
                        self.templates[idx] = Some(cells[i].mask_16);
                    }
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
            self.unmatched_frames = 0;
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
                self.unmatched_frames = 0;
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
                    self.unmatched_frames = 0;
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
                        self.unmatched_frames = 0;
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
                    self.unmatched_frames = 0;
                    self.learn_templates(&cells, &cand, flipped);
                    self.board = Some(cand.clone());
                    self.last_move = Some(mv);
                    return Some((rect, cand, self.my_color, Some(mv), true));
                }
            }

            // Debounce transient animation/drag frames before full resync
            self.unmatched_frames = self.unmatched_frames.saturating_add(1);
            if self.unmatched_frames < 3 {
                return Some((rect, prev.clone(), self.my_color, None, false));
            }
            self.unmatched_frames = 0;

            // If board jumped >2 plies (e.g. game reset/navigation), re-sync via vision AI + highlight turn
            let turn = detect_turn_from_highlight(&cells).unwrap_or(prev.turn);
            let resync = self.build_from_vision(&cells, flipped, turn);
            self.board = Some(resync.clone());
            self.last_move = None;
            return Some((rect, resync, self.my_color, None, true));
        }

        // Initial mid-game detection via 16x16 vision classifier + highlight turn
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
        let turn = detect_turn_from_highlight(&cells).unwrap_or(self.my_color);
        let b = self.build_from_vision(&cells, flipped, turn);
        self.board = Some(b.clone());
        Some((rect, b, self.my_color, None, true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pawn_not_classified_as_bishop() {
        let pawn = CellFeatures {
            color: Some(Color::White),
            highlighted: false,
            mask_16: [0.0; 256],
            height_frac: 0.6875,
            top_w: 0.08,
            upper_w: 0.18,
            mid_w: 0.25,
            base_w: 0.42,
            asym: 0.04,
            fill: 0.24,
        };
        assert_eq!(classify_geometric(&pawn), PieceType::Pawn);

        let bishop = CellFeatures {
            color: Some(Color::White),
            highlighted: false,
            mask_16: [0.0; 256],
            height_frac: 1.00,
            top_w: 0.27,
            upper_w: 0.56,
            mid_w: 0.62,
            base_w: 0.70,
            asym: 0.06,
            fill: 0.54,
        };
        assert_eq!(classify_geometric(&bishop), PieceType::Bishop);
    }

    #[test]
    fn highlight_detects_opponent_turn() {
        let mut cells = std::array::from_fn(|_| CellFeatures::default());
        // White piece moved onto highlighted square -> Black's turn
        cells[36].highlighted = true;
        cells[36].color = Some(Color::White);
        cells[52].highlighted = true;
        cells[52].color = None;
        assert_eq!(detect_turn_from_highlight(&cells), Some(Color::Black));

        // Black piece moved onto highlighted square -> White's turn
        cells[36].color = Some(Color::Black);
        assert_eq!(detect_turn_from_highlight(&cells), Some(Color::White));
    }
}
