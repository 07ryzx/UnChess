use std::ffi::c_void;
use std::ptr::null_mut;

use crate::mods::{ModFilter, ModItem};
use crate::openings::{self, Category};
use crate::updater::CURRENT_VERSION;
use crate::win::*;

pub const PANEL_W: f32 = 318.0;
pub const HEAD_H: f32 = 42.0;
pub const TABS_H: f32 = 34.0;
pub const CTRL_H: f32 = 58.0;
pub const FAB_SZ: f32 = 42.0;

// 100% solid opaque Chess.com dark palette (no translucency)
const C_BG: u32 = 0xFF262522;
const C_HEAD: u32 = 0xFF1D1C19;
const C_CARD: u32 = 0xFF2F2E2A;
const C_BORDER: u32 = 0xFF42403A;
const C_DIV: u32 = 0xFF36342F;
const C_BTN: u32 = 0xFF35332E;
const C_BTN_HOV: u32 = 0xFF42403A;
const C_TRACK: u32 = 0xFF3C3A35;

const C_GREEN: u32 = 0xFF81B64C;
const C_GREEN_HI: u32 = 0xFFA3D160;
const C_GREEN_SH: u32 = 0xFF4E7837;
const C_SLATE: u32 = 0xFF989795;
const C_RED: u32 = 0xFFE0524F;
const C_ORANGE: u32 = 0xFFE69F45;
const C_CYAN: u32 = 0xFF1BACA6;
const C_BLUE: u32 = 0xFF5C8BB0;
const C_YELLOW: u32 = 0xFFF7C631;
const C_BOOK: u32 = 0xFFA88865;

const C_TEXT_W: u32 = 0xFFFFFFFF;
const C_TEXT_P: u32 = 0xFFEEEED2;
const C_TEXT_S: u32 = 0xFFCECCC8;
const C_TEXT_M: u32 = 0xFF92908C;

// Solid tinted active backgrounds (zero transparency)
const C_ON_G_BG: u32 = 0xFF303F25;
const C_ON_G_BD: u32 = 0xFF81B64C;
const C_ON_O_BG: u32 = 0xFF423220;
const C_ON_O_BD: u32 = 0xFFE69F45;
const C_ON_R_BG: u32 = 0xFF422524;
const C_ON_R_BD: u32 = 0xFFE0524F;

#[derive(Clone, Default)]
pub struct Arrow {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub color: u32,
    pub width: f64,
    pub opacity: f64,
}

#[derive(Clone, Default)]
pub struct Row {
    pub rank: i32,
    pub mv: String,
    pub eval: String,
    pub pct: String,
    pub pv: String,
    pub best: bool,
}

#[derive(Clone, Default)]
pub struct Badge {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub color: u32,
    pub symbol: String,
}

#[derive(Clone, Default)]
pub struct ClassCounts {
    pub brilliant: u16,
    pub great: u16,
    pub best: u16,
    pub book: u16,
    pub good: u16,
    pub inaccuracy: u16,
    pub mistake: u16,
    pub blunder: u16,
}

#[derive(Clone)]
pub struct UiState {
    pub visible: bool,
    pub fab_visible: bool,
    pub enabled: bool,
    pub show_opp: bool,
    pub show_arrows: bool,
    pub hide_shot: bool,
    pub hide_rec: bool,
    pub move_class: bool,
    pub best_only: bool,
    pub show_pv: bool,
    pub show_eval: bool,
    pub preview_open: bool,
    pub depth: i32,
    pub human_elo: i32,
    pub book_cat: Category,
    pub book_idx: usize,
    pub picker_open: bool,
    pub active_tab: u8, // 0=Home, 1=Chess, 2=Cheats, 3=Mods
    pub mod_filter: ModFilter,
    pub mods: Vec<ModItem>,
    pub my_turn: bool,
    pub accuracy: i32,
    pub counts: ClassCounts,
    pub eval_white_pct: f64,
    pub panel_x: f64,
    pub panel_y: f64,
    pub fab_x: f64,
    pub fab_y: f64,
    pub site: String,
    pub my_color: String,
    pub phase: String,
    pub material: String,
    pub fen: String,
    pub head_eval: String,
    pub subtitle: String,
    pub status: String,
    pub note: String,
    pub opp_notify: String,
    pub update_status: String,
    pub update_busy: bool,
    pub rows: Vec<Row>,
    pub arrows: Vec<Arrow>,
    pub badge: Badge,
    pub rev: u64,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            visible: true,
            fab_visible: true,
            enabled: true,
            show_opp: false,
            show_arrows: true,
            hide_shot: true,
            hide_rec: true,
            move_class: true,
            best_only: false,
            show_pv: true,
            show_eval: true,
            preview_open: false,
            depth: 7,
            human_elo: 1600,
            book_cat: Category::Auto,
            book_idx: 0,
            picker_open: false,
            active_tab: 2,
            mod_filter: ModFilter::All,
            mods: crate::mods::default_mods(),
            my_turn: true,
            accuracy: 100,
            counts: ClassCounts::default(),
            eval_white_pct: 50.0,
            panel_x: 80.0,
            panel_y: 80.0,
            fab_x: 20.0,
            fab_y: 120.0,
            site: String::new(),
            my_color: "White".into(),
            phase: "Opening".into(),
            material: "Even".into(),
            fen: String::new(),
            head_eval: String::new(),
            subtitle: "BEST MOVES".into(),
            status: "Waiting for supported board\u{2026}".into(),
            note: String::new(),
            opp_notify: String::new(),
            update_status: format!("v{CURRENT_VERSION} \u{00B7} nightly channel"),
            update_busy: false,
            rows: Vec::new(),
            arrows: Vec::new(),
            badge: Badge::default(),
            rev: 1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    None,
    Kill,
    Close,
    TabHome,
    TabChess,
    TabCheats,
    TabMods,
    HeroToggle,
    PreviewToggle,
    CheckUpdate,
    MoveClassToggle,
    ResetStats,
    OppToggle,
    ArrowsToggle,
    HideShot,
    HideRec,
    BestOnly,
    Pv,
    EvalBar,
    Depth,
    Human,
    PickerBtn,
    CopyFen,
    PkAuto,
    PkGambit,
    PkDefense,
    PkStrategy,
    PkItem(usize),
    ModFilterAll,
    ModFilterChess,
    ModFilterLichess,
    ModFilterDuolingo,
    ModAdd,
    ModToggle(usize),
    ModConfig(usize),
    ModDelete(usize),
}

pub struct HitBoxes {
    pub kill: RectF,
    pub close: RectF,
    pub tabs: [RectF; 4],
    pub hero: RectF,
    pub preview_btn: RectF,
    pub check_update: RectF,
    pub move_class: RectF,
    pub reset_stats: RectF,
    pub opp: RectF,
    pub arrows: RectF,
    pub shot: RectF,
    pub rec: RectF,
    pub best: RectF,
    pub pv: RectF,
    pub eval: RectF,
    pub depth: RectF,
    pub fen: RectF,
    pub human: RectF,
    pub picker: RectF,
    pub pk_auto: RectF,
    pub pk_gambit: RectF,
    pub pk_defense: RectF,
    pub pk_strategy: RectF,
    pub pk_items: [RectF; 20],
    pub mod_filters: [RectF; 4],
    pub mod_add: RectF,
    pub mod_rows: Vec<(usize, RectF, RectF, RectF)>, // (real_idx, toggle, cfg, del)
}

pub fn filtered_mod_indices(s: &UiState) -> Vec<usize> {
    s.mods
        .iter()
        .enumerate()
        .filter(|(_, m)| s.mod_filter.matches(&m.sites))
        .map(|(i, _)| i)
        .collect()
}

pub fn panel_height_css(s: &UiState) -> f32 {
    let mut h = HEAD_H + TABS_H;
    if s.active_tab == 0 {
        return h + if s.preview_open { 356.0 } else { 228.0 };
    }
    if s.active_tab == 1 {
        return h + 154.0;
    }
    if s.active_tab == 3 {
        let count = filtered_mod_indices(s).len().min(6);
        return h + 34.0 + count as f32 * 48.0 + 38.0;
    }
    if s.picker_open {
        return h + 30.0 + 26.0 + 10.0 * 23.0 + 12.0;
    }
    h += CTRL_H + 6.0;
    if !s.opp_notify.is_empty() && s.enabled { h += 26.0; }
    if !s.enabled || s.rows.is_empty() {
        h += 40.0;
    } else {
        h += 20.0;
        for r in &s.rows {
            h += if s.show_pv && !r.pv.is_empty() { 43.0 } else { 29.0 };
        }
        h += 8.0;
    }
    h += 56.0;
    if !s.note.is_empty() { h += 22.0; }
    h
}

pub fn compute_hits(s: &UiState, fw: f32, sc: f32, fh: f32) -> HitBoxes {
    let head_h = HEAD_H * sc;
    let tabs_h = TABS_H * sc;
    let pad = 11.0 * sc;
    let ibtn = 24.0 * sc;
    let close = RectF { x: fw - ibtn - 7.0 * sc, y: (head_h - ibtn) / 2.0, width: ibtn, height: ibtn };
    let kill = RectF { x: close.x - ibtn - 3.0 * sc, y: (head_h - ibtn) / 2.0, width: ibtn, height: ibtn };
    let tw = fw / 4.0;
    let tabs = [
        RectF { x: 0.0, y: head_h, width: tw, height: tabs_h },
        RectF { x: tw, y: head_h, width: tw, height: tabs_h },
        RectF { x: tw * 2.0, y: head_h, width: tw, height: tabs_h },
        RectF { x: tw * 3.0, y: head_h, width: tw, height: tabs_h },
    ];
    let body_top = head_h + tabs_h;
    let hero = RectF { x: pad, y: body_top + 11.0 * sc, width: fw - pad * 2.0, height: 34.0 * sc };
    let preview_btn = RectF { x: pad, y: body_top + 114.0 * sc, width: (fw - pad * 2.0 - 6.0 * sc) * 0.44, height: 28.0 * sc };
    let check_update = RectF {
        x: preview_btn.x + preview_btn.width + 6.0 * sc,
        y: body_top + 114.0 * sc,
        width: (fw - pad * 2.0 - 6.0 * sc) * 0.56,
        height: 28.0 * sc,
    };

    let move_class = RectF { x: pad, y: body_top + 12.0 * sc, width: fw - pad * 2.0, height: 28.0 * sc };
    let reset_stats = RectF { x: pad, y: body_top + 118.0 * sc, width: fw - pad * 2.0, height: 24.0 * sc };

    let gap_x = 6.0 * sc;
    let btn_w = (fw - pad * 2.0 - gap_x) / 2.0;
    let btn_h = 22.0 * sc;
    let top_y = body_top + 6.0 * sc;
    let bot_y = top_y + btn_h + 5.0 * sc;

    let foot_h = (if !s.note.is_empty() { 76.0 } else { 54.0 }) * sc;
    let foot_y = fh - foot_h;
    let pill_y = foot_y + 6.0 * sc;
    let pill_h = 20.0 * sc;
    let p_gap = 4.0 * sc;
    let pw = (fw - pad * 2.0 - p_gap * 4.0) / 5.0;
    let pill_y2 = pill_y + pill_h + 4.0 * sc;
    let half_w = (fw - pad * 2.0 - p_gap) / 2.0;

    let cw = (fw - pad * 2.0 - 8.0 * sc) / 3.0;
    let pk_gambit = RectF { x: pad, y: body_top + 6.0 * sc, width: cw, height: 22.0 * sc };
    let pk_defense = RectF { x: pad + cw + 4.0 * sc, y: body_top + 6.0 * sc, width: cw, height: 22.0 * sc };
    let pk_strategy = RectF { x: pad + (cw + 4.0 * sc) * 2.0, y: body_top + 6.0 * sc, width: cw, height: 22.0 * sc };
    let pk_auto = RectF { x: pad, y: body_top + 32.0 * sc, width: fw - pad * 2.0, height: 21.0 * sc };
    let mut pk_items = [RectF { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }; 20];
    let iw = (fw - pad * 2.0 - 5.0 * sc) / 2.0;
    for i in 0..20 {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        pk_items[i] = RectF { x: pad + col * (iw + 5.0 * sc), y: body_top + 58.0 * sc + row * 23.0 * sc, width: iw, height: 20.0 * sc };
    }

    let fw_m = (fw - pad * 2.0 - 3.0 * 4.0 * sc) / 4.0;
    let mod_filters = [
        RectF { x: pad, y: body_top + 7.0 * sc, width: fw_m, height: 21.0 * sc },
        RectF { x: pad + (fw_m + 4.0 * sc), y: body_top + 7.0 * sc, width: fw_m, height: 21.0 * sc },
        RectF { x: pad + (fw_m + 4.0 * sc) * 2.0, y: body_top + 7.0 * sc, width: fw_m, height: 21.0 * sc },
        RectF { x: pad + (fw_m + 4.0 * sc) * 3.0, y: body_top + 7.0 * sc, width: fw_m, height: 21.0 * sc },
    ];
    let mut mod_rows = Vec::new();
    let mut my = body_top + 34.0 * sc;
    for idx in filtered_mod_indices(s).into_iter().take(6) {
        let del_r = RectF { x: fw - pad - 24.0 * sc, y: my + 8.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
        let cfg_r = RectF { x: del_r.x - 23.0 * sc, y: my + 8.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
        let tog_r = RectF { x: cfg_r.x - 34.0 * sc, y: my + 9.0 * sc, width: 30.0 * sc, height: 18.0 * sc };
        mod_rows.push((idx, tog_r, cfg_r, del_r));
        my += 48.0 * sc;
    }
    let mod_add = RectF { x: pad, y: fh - 32.0 * sc, width: fw - pad * 2.0, height: 24.0 * sc };

    HitBoxes {
        kill, close, tabs, hero, preview_btn, check_update, move_class, reset_stats,
        opp: RectF { x: pad, y: top_y, width: btn_w, height: btn_h },
        arrows: RectF { x: pad + btn_w + gap_x, y: top_y, width: btn_w, height: btn_h },
        shot: RectF { x: pad, y: bot_y, width: btn_w, height: btn_h },
        rec: RectF { x: pad + btn_w + gap_x, y: bot_y, width: btn_w, height: btn_h },
        best: RectF { x: pad, y: pill_y, width: pw * 1.15, height: pill_h },
        pv: RectF { x: pad + pw * 1.15 + p_gap, y: pill_y, width: pw * 0.75, height: pill_h },
        eval: RectF { x: pad + pw * 1.90 + p_gap * 2.0, y: pill_y, width: pw * 1.05, height: pill_h },
        depth: RectF { x: pad + pw * 2.95 + p_gap * 3.0, y: pill_y, width: pw * 1.05, height: pill_h },
        fen: RectF { x: pad + pw * 4.00 + p_gap * 4.0, y: pill_y, width: pw, height: pill_h },
        human: RectF { x: pad, y: pill_y2, width: half_w * 0.65, height: pill_h },
        picker: RectF { x: pad + half_w * 0.65 + p_gap, y: pill_y2, width: (fw - pad * 2.0) - half_w * 0.65 - p_gap, height: pill_h },
        pk_auto, pk_gambit, pk_defense, pk_strategy, pk_items,
        mod_filters, mod_add, mod_rows,
    }
}

pub fn in_rect(r: &RectF, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height
}

pub struct Surface {
    pub dib: HBITMAP,
    pub dc: HDC,
    pub w: i32,
    pub h: i32,
}

impl Surface {
    pub fn new() -> Self { Self { dib: null_mut(), dc: null_mut(), w: 0, h: 0 } }
    pub fn ensure(&mut self, screen: HDC, w: i32, h: i32) -> bool {
        if w <= 0 || h <= 0 { return false; }
        if !self.dib.is_null() && self.w == w && self.h == h { return true; }
        self.release();
        unsafe {
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB,
                    biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0,
                },
                bmiColors: [0],
            };
            let mut bits: *mut c_void = null_mut();
            let dib = CreateDIBSection(screen, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if dib.is_null() || bits.is_null() { return false; }
            let dc = CreateCompatibleDC(screen);
            if dc.is_null() { DeleteObject(dib); return false; }
            SelectObject(dc, dib);
            self.dib = dib;
            self.dc = dc;
            self.w = w;
            self.h = h;
            true
        }
    }
    pub fn release(&mut self) {
        unsafe {
            if !self.dib.is_null() { DeleteObject(self.dib); }
            if !self.dc.is_null() { DeleteDC(self.dc); }
        }
        self.dib = null_mut();
        self.dc = null_mut();
        self.w = 0;
        self.h = 0;
    }
}

struct Gp(*mut c_void);
impl Drop for Gp {
    fn drop(&mut self) { unsafe { GdipDeleteGraphics(self.0); } }
}

unsafe fn mk_gp(surf: &Surface) -> Option<Gp> {
    let mut g = null_mut();
    if GdipCreateFromHDC(surf.dc, &mut g) != 0 || g.is_null() { return None; }
    GdipSetSmoothingMode(g, 4); // AntiAlias
    GdipSetTextRenderingHint(g, 5); // ClearTypeGridFit
    Some(Gp(g))
}

unsafe fn round_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    let mut path = null_mut();
    GdipCreatePath(0, &mut path);
    let r = r.min(w / 2.0).min(h / 2.0).max(0.5);
    let d = r * 2.0;
    GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(path);
    path
}

unsafe fn fill_rr(g: *mut c_void, col: u32, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let mut br = null_mut();
    GdipCreateSolidFill(col, &mut br);
    let p = round_path(x, y, w, h, r);
    GdipFillPath(g, br, p);
    GdipDeletePath(p);
    GdipDeleteBrush(br);
}

unsafe fn stroke_rr(g: *mut c_void, col: u32, lw: f32, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    let p = round_path(x, y, w, h, r);
    GdipDrawPath(g, pen, p);
    GdipDeletePath(p);
    GdipDeletePen(pen);
}

unsafe fn line(g: *mut c_void, col: u32, lw: f32, x1: f32, y1: f32, x2: f32, y2: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipDrawLine(g, pen, x1, y1, x2, y2);
    GdipDeletePen(pen);
}

unsafe fn fill_circle(g: *mut c_void, col: u32, x: f32, y: f32, w: f32, h: f32) {
    let mut br = null_mut();
    GdipCreateSolidFill(col, &mut br);
    GdipFillEllipse(g, br, x, y, w, h);
    GdipDeleteBrush(br);
}

unsafe fn open_ui_font_family() -> *mut c_void {
    for name in ["Segoe UI Variable Text", "Segoe UI Variable Display", "Inter", "Segoe UI"] {
        let wn = wide(name);
        let mut fam = null_mut();
        if GdipCreateFontFamilyFromName(wn.as_ptr(), null_mut(), &mut fam) == 0 && !fam.is_null() {
            return fam;
        }
    }
    null_mut()
}

unsafe fn text(g: *mut c_void, s: &str, size: f32, bold: bool, col: u32, x: f32, y: f32, w: f32, h: f32, align: i32) {
    if s.is_empty() || w <= 1.0 || h <= 1.0 { return; }
    let fam = open_ui_font_family();
    if fam.is_null() { return; }
    let mut font = null_mut();
    GdipCreateFont(fam, size.max(7.5), if bold { 1 } else { 0 }, 2, &mut font);
    let mut fmt = null_mut();
    GdipCreateStringFormat(0, 0, &mut fmt);
    GdipSetStringFormatAlign(fmt, align);
    GdipSetStringFormatLineAlign(fmt, 1);
    GdipSetStringFormatFlags(fmt, 0x1000);
    let mut br = null_mut();
    GdipCreateSolidFill(col, &mut br);
    let ws = wide(s);
    let rf = RectF { x, y, width: w, height: h };
    GdipDrawString(g, ws.as_ptr(), (ws.len() - 1) as i32, font, &rf, fmt, br);
    GdipDeleteBrush(br);
    GdipDeleteStringFormat(fmt);
    GdipDeleteFont(font);
    GdipDeleteFontFamily(fam);
}

/* ---------- Custom Vector Logo & Icons ---------- */

// Chess.com-style green pawn emblem for UnChess
unsafe fn draw_unchess_logo(g: *mut c_void, x: f32, y: f32, sz: f32, active: bool) {
    let body = if active { C_GREEN } else { C_SLATE };
    let hi = if active { C_GREEN_HI } else { C_TEXT_S };
    let sh = if active { C_GREEN_SH } else { 0xFF5A5956 };
    // Base pedestal
    fill_rr(g, sh, x + sz * 0.14, y + sz * 0.72, sz * 0.72, sz * 0.22, sz * 0.10);
    fill_rr(g, body, x + sz * 0.18, y + sz * 0.68, sz * 0.64, sz * 0.20, sz * 0.09);
    // Body neck
    let mut p = null_mut();
    GdipCreatePath(0, &mut p);
    GdipStartPathFigure(p);
    GdipAddPathLine(p, x + sz * 0.34, y + sz * 0.38, x + sz * 0.66, y + sz * 0.38);
    GdipAddPathLine(p, x + sz * 0.66, y + sz * 0.38, x + sz * 0.76, y + sz * 0.70);
    GdipAddPathLine(p, x + sz * 0.76, y + sz * 0.70, x + sz * 0.24, y + sz * 0.70);
    GdipClosePathFigure(p);
    let mut br = null_mut();
    GdipCreateSolidFill(body, &mut br);
    GdipFillPath(g, br, p);
    GdipDeleteBrush(br);
    GdipDeletePath(p);
    // Collar ring
    fill_rr(g, hi, x + sz * 0.28, y + sz * 0.36, sz * 0.44, sz * 0.10, sz * 0.05);
    // Head
    fill_circle(g, body, x + sz * 0.26, y + sz * 0.04, sz * 0.48, sz * 0.44);
    // Sheen highlight on head
    fill_circle(g, hi, x + sz * 0.34, y + sz * 0.10, sz * 0.16, sz * 0.14);
}

unsafe fn draw_icon_power(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipSetPenStartCap(pen, 2);
    GdipSetPenEndCap(pen, 2);
    let mut path = null_mut();
    GdipCreatePath(0, &mut path);
    GdipAddPathArc(path, cx - r, cy - r, r * 2.0, r * 2.0, -52.0, 284.0);
    GdipDrawPath(g, pen, path);
    GdipDeletePath(path);
    GdipDrawLine(g, pen, cx, cy - r - 1.5, cx, cy - 0.5);
    GdipDeletePen(pen);
}

unsafe fn draw_icon_close(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipSetPenStartCap(pen, 2);
    GdipSetPenEndCap(pen, 2);
    GdipDrawLine(g, pen, cx - r, cy - r, cx + r, cy + r);
    GdipDrawLine(g, pen, cx + r, cy - r, cx - r, cy + r);
    GdipDeletePen(pen);
}

unsafe fn draw_icon_home(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipSetPenLineJoin(pen, 2);
    let mut p = null_mut();
    GdipCreatePath(0, &mut p);
    GdipAddPathLine(p, cx - r, cy + 0.5, cx, cy - r);
    GdipAddPathLine(p, cx, cy - r, cx + r, cy + 0.5);
    GdipDrawPath(g, pen, p);
    GdipDeletePath(p);
    let mut p2 = null_mut();
    GdipCreatePath(0, &mut p2);
    GdipAddPathLine(p2, cx - r * 0.68, cy - 0.5, cx - r * 0.68, cy + r * 0.9);
    GdipAddPathLine(p2, cx - r * 0.68, cy + r * 0.9, cx + r * 0.68, cy + r * 0.9);
    GdipAddPathLine(p2, cx + r * 0.68, cy + r * 0.9, cx + r * 0.68, cy - 0.5);
    GdipDrawPath(g, pen, p2);
    GdipDeletePath(p2);
    GdipDeletePen(pen);
}

unsafe fn draw_icon_chess(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32) {
    fill_circle(g, col, cx - r * 0.45, cy - r * 0.95, r * 0.9, r * 0.85);
    fill_rr(g, col, cx - r * 0.58, cy - r * 0.12, r * 1.16, r * 0.28, r * 0.12);
    fill_rr(g, col, cx - r * 0.72, cy + r * 0.55, r * 1.44, r * 0.35, r * 0.12);
    fill_rr(g, col, cx - r * 0.42, cy + r * 0.1, r * 0.84, r * 0.55, r * 0.1);
}

unsafe fn draw_icon_bolt(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32) {
    let mut p = null_mut();
    GdipCreatePath(0, &mut p);
    GdipStartPathFigure(p);
    GdipAddPathLine(p, cx + r * 0.15, cy - r, cx - r * 0.65, cy + r * 0.1);
    GdipAddPathLine(p, cx - r * 0.65, cy + r * 0.1, cx + r * 0.02, cy + r * 0.1);
    GdipAddPathLine(p, cx + r * 0.02, cy + r * 0.1, cx - r * 0.18, cy + r);
    GdipAddPathLine(p, cx - r * 0.18, cy + r, cx + r * 0.68, cy - r * 0.12);
    GdipAddPathLine(p, cx + r * 0.68, cy - r * 0.12, cx + r * 0.0, cy - r * 0.12);
    GdipClosePathFigure(p);
    let mut br = null_mut();
    GdipCreateSolidFill(col, &mut br);
    GdipFillPath(g, br, p);
    GdipDeleteBrush(br);
    GdipDeletePath(p);
}

unsafe fn draw_icon_mods(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipDrawLine(g, pen, cx - r, cy - r * 0.5, cx + r, cy - r * 0.5);
    GdipDrawLine(g, pen, cx - r, cy + r * 0.5, cx + r, cy + r * 0.5);
    GdipDeletePen(pen);
    fill_circle(g, col, cx - r * 0.45, cy - r * 0.85, r * 0.7, r * 0.7);
    fill_circle(g, col, cx + r * 0.05, cy + r * 0.15, r * 0.7, r * 0.7);
}

unsafe fn draw_icon_gear(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipDrawEllipse(g, pen, cx - r * 0.55, cy - r * 0.55, r * 1.1, r * 1.1);
    for k in 0..6 {
        let a = (k as f32) * std::f32::consts::PI / 3.0;
        GdipDrawLine(g, pen, cx + a.cos() * r * 0.58, cy + a.sin() * r * 0.58, cx + a.cos() * r, cy + a.sin() * r);
    }
    GdipDeletePen(pen);
}

unsafe fn draw_icon_trash(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipDrawLine(g, pen, cx - r * 0.85, cy - r * 0.5, cx + r * 0.85, cy - r * 0.5);
    GdipDrawLine(g, pen, cx - r * 0.35, cy - r * 0.8, cx + r * 0.35, cy - r * 0.8);
    let mut p = null_mut();
    GdipCreatePath(0, &mut p);
    GdipAddPathLine(p, cx - r * 0.65, cy - r * 0.45, cx - r * 0.5, cy + r * 0.85);
    GdipAddPathLine(p, cx - r * 0.5, cy + r * 0.85, cx + r * 0.5, cy + r * 0.85);
    GdipAddPathLine(p, cx + r * 0.5, cy + r * 0.85, cx + r * 0.65, cy - r * 0.45);
    GdipDrawPath(g, pen, p);
    GdipDeletePath(p);
    GdipDeletePen(pen);
}

unsafe fn draw_icon_eye(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32, slashed: bool) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipDrawEllipse(g, pen, cx - r, cy - r * 0.55, r * 2.0, r * 1.1);
    fill_circle(g, col, cx - r * 0.28, cy - r * 0.28, r * 0.56, r * 0.56);
    if slashed {
        GdipDrawLine(g, pen, cx - r * 0.85, cy + r * 0.7, cx + r * 0.85, cy - r * 0.7);
    }
    GdipDeletePen(pen);
}

unsafe fn draw_icon_arrow_diag(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipSetPenStartCap(pen, 2);
    GdipSetPenEndCap(pen, 2);
    GdipDrawLine(g, pen, cx - r * 0.7, cy + r * 0.7, cx + r * 0.6, cy - r * 0.6);
    GdipDrawLine(g, pen, cx + r * 0.05, cy - r * 0.6, cx + r * 0.65, cy - r * 0.6);
    GdipDrawLine(g, pen, cx + r * 0.65, cy - r * 0.6, cx + r * 0.65, cy + r * 0.05);
    GdipDeletePen(pen);
}

// Mini live Chess.com board preview rendered directly inside the Home tab
unsafe fn draw_preview_board(g: *mut c_void, x: f32, y: f32, size: f32, sc: f32) {
    let cell = size / 8.0;
    fill_rr(g, 0xFF1A1916, x - 2.0 * sc, y - 2.0 * sc, size + 4.0 * sc, size + 4.0 * sc, 5.0 * sc);
    for r in 0..8 {
        for c in 0..8 {
            let sq_col = if (r == 4 && c == 4) || (r == 6 && c == 4) {
                if (r + c) % 2 == 0 { 0xFFF5F682 } else { 0xFFBBCB2B }
            } else if (r + c) % 2 == 0 {
                0xFFEEEED2
            } else {
                0xFF769656
            };
            let mut br = null_mut();
            GdipCreateSolidFill(sq_col, &mut br);
            GdipFillRectangle(g, br, x + c as f32 * cell, y + r as f32 * cell, cell, cell);
            GdipDeleteBrush(br);
        }
    }
    // Simple stylized chess piece dots/silhouettes for preview
    let pieces = [
        (0, 0, false), (0, 1, false), (0, 2, false), (0, 3, false), (0, 4, false), (0, 5, false), (0, 7, false),
        (1, 0, false), (1, 1, false), (1, 2, false), (1, 3, false), (1, 5, false), (1, 6, false), (1, 7, false),
        (3, 4, false), (2, 2, false),
        (4, 4, true), (5, 5, true),
        (6, 0, true), (6, 1, true), (6, 2, true), (6, 3, true), (6, 5, true), (6, 6, true), (6, 7, true),
        (7, 0, true), (7, 1, true), (7, 2, true), (7, 3, true), (7, 4, true), (7, 5, true), (7, 7, true),
    ];
    for (r, c, is_w) in pieces {
        let cx = x + (c as f32 + 0.5) * cell;
        let cy = y + (r as f32 + 0.5) * cell;
        let fill = if is_w { 0xFFF8F8F2 } else { 0xFF33312E };
        let rim = if is_w { 0xFF3A3834 } else { 0xFF151412 };
        fill_circle(g, rim, cx - cell * 0.30, cy - cell * 0.28, cell * 0.60, cell * 0.60);
        fill_circle(g, fill, cx - cell * 0.23, cy - cell * 0.21, cell * 0.46, cell * 0.46);
    }
    // Green best arrow (Bf1 -> c4)
    let a1 = Arrow {
        x1: (x + 5.5 * cell) as f64, y1: (y + 7.5 * cell) as f64,
        x2: (x + 2.5 * cell) as f64, y2: (y + 4.5 * cell) as f64,
        color: C_GREEN, width: (cell * 0.20) as f64, opacity: 1.0,
    };
    let a2 = Arrow {
        x1: (x + 1.5 * cell) as f64, y1: (y + 7.5 * cell) as f64,
        x2: (x + 2.5 * cell) as f64, y2: (y + 5.5 * cell) as f64,
        color: C_BLUE, width: (cell * 0.14) as f64, opacity: 0.92,
    };
    draw_arrow(g, &a2, 1.0, 0, 0);
    draw_arrow(g, &a1, 1.0, 0, 0);
    // Move classification badge beside moved pawn on e4
    let bx = x + 4.82 * cell;
    let by = y + 4.18 * cell;
    let br = (cell * 0.36).max(5.5);
    fill_circle(g, C_GREEN, bx - br, by - br, br * 2.0, br * 2.0);
    text(g, "\u{2605}", br * 1.15, true, C_TEXT_W, bx - br, by - br, br * 2.0, br * 2.0, 1);
}

/* ---------- Layered Window Present & Renderers ---------- */

pub unsafe fn present(hwnd: HWND, dc: HDC, screen: HDC, w: i32, h: i32) {
    let sz = SIZE { cx: w, cy: h };
    let src = POINT { x: 0, y: 0 };
    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA };
    UpdateLayeredWindow(hwnd, screen, null_mut(), &sz, dc, &src, 0, &blend, ULW_ALPHA);
}

unsafe fn draw_arrow(g: *mut c_void, a: &Arrow, sc: f64, vx: i32, vy: i32) {
    let x1 = (a.x1 * sc) as f32 - vx as f32;
    let y1 = (a.y1 * sc) as f32 - vy as f32;
    let x2 = (a.x2 * sc) as f32 - vx as f32;
    let y2 = (a.y2 * sc) as f32 - vy as f32;
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 2.0 { return; }
    let w = (a.width * sc).max(2.5) as f32;
    let alpha = ((a.opacity.clamp(0.0, 1.0) * 255.0).round() as u32) << 24;
    let argb = alpha | (a.color & 0x00FFFFFF);
    let ang = dy.atan2(dx);
    let head_l = (w * 2.4).max(10.0 * sc as f32);
    let head_w = (w * 1.15).max(6.0 * sc as f32);
    let sx2 = x2 - ang.cos() * head_l * 0.65;
    let sy2 = y2 - ang.sin() * head_l * 0.65;

    let mut pen = null_mut();
    GdipCreatePen1(argb, w, 2, &mut pen);
    GdipSetPenStartCap(pen, 2);
    GdipSetPenEndCap(pen, 0);
    GdipSetPenLineJoin(pen, 2);
    GdipDrawLine(g, pen, x1, y1, sx2, sy2);
    GdipDeletePen(pen);

    let bx1 = x2 - ang.cos() * head_l - ang.sin() * head_w;
    let by1 = y2 - ang.sin() * head_l + ang.cos() * head_w;
    let bx2 = x2 - ang.cos() * head_l + ang.sin() * head_w;
    let by2 = y2 - ang.sin() * head_l - ang.cos() * head_w;
    let mut path = null_mut();
    GdipCreatePath(0, &mut path);
    GdipStartPathFigure(path);
    GdipAddPathLine(path, x2, y2, bx1, by1);
    GdipAddPathLine(path, bx1, by1, bx2, by2);
    GdipClosePathFigure(path);
    let mut br = null_mut();
    GdipCreateSolidFill(argb, &mut br);
    GdipFillPath(g, br, path);
    GdipDeleteBrush(br);
    GdipDeletePath(path);
}

unsafe fn draw_badge(g: *mut c_void, b: &Badge, sc: f64, vx: i32, vy: i32) {
    if !b.active { return; }
    let cx = (b.x * sc) as f32 - vx as f32;
    let cy = (b.y * sc) as f32 - vy as f32;
    let r = (b.radius * sc).max(8.5) as f32;
    let argb = 0xFF000000 | (b.color & 0x00FFFFFF);
    fill_circle(g, argb, cx - r, cy - r, r * 2.0, r * 2.0);
    let mut pen = null_mut();
    GdipCreatePen1(0xFFFFFFFF, (1.6 * sc as f32).max(1.2), 2, &mut pen);
    GdipDrawEllipse(g, pen, cx - r, cy - r, r * 2.0, r * 2.0);
    GdipDeletePen(pen);
    let fsz = if b.symbol.len() > 1 { r * 0.88 } else { r * 1.12 };
    text(g, &b.symbol, fsz, true, 0xFFFFFFFF, cx - r, cy - r, r * 2.0, r * 2.0, 1);
}

pub unsafe fn render_arrows(surf: &mut Surface, hwnd: HWND, s: &UiState, d_scale: f64, show_ok: bool) {
    let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    let has = show_ok && ((s.enabled && !s.arrows.is_empty()) || s.badge.active);
    if !has || vw <= 0 || vh <= 0 {
        ShowWindow(hwnd, SW_HIDE);
        return;
    }
    let mut cur = RECT::default();
    GetWindowRect(hwnd, &mut cur);
    if cur.left != vx || cur.top != vy || (cur.right - cur.left) != vw || (cur.bottom - cur.top) != vh {
        SetWindowPos(hwnd, HWND_TOPMOST, vx, vy, vw, vh, SWP_NOACTIVATE);
    }
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    let scr = GetDC(null_mut());
    if surf.ensure(scr, vw, vh) {
        if let Some(gp) = mk_gp(surf) {
            GdipGraphicsClear(gp.0, 0x00000000);
            if s.enabled {
                for a in s.arrows.iter().rev() {
                    draw_arrow(gp.0, a, d_scale, vx, vy);
                }
            }
            if s.badge.active {
                draw_badge(gp.0, &s.badge, d_scale, vx, vy);
            }
        }
        present(hwnd, surf.dc, scr, vw, vh);
    }
    ReleaseDC(null_mut(), scr);
}

pub unsafe fn render_panel(
    surf: &mut Surface, hwnd: HWND, s: &UiState, d_scale: f64, hover: Hit,
    show_ok: bool, moved: bool,
) {
    let pw = (PANEL_W as f64 * d_scale).round() as i32;
    let ph = (panel_height_css(s) as f64 * d_scale).round() as i32;
    if !show_ok || !s.visible || pw <= 0 || ph <= 0 {
        ShowWindow(hwnd, SW_HIDE);
        return;
    }
    let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    if !moved {
        let px = ((s.panel_x * d_scale).round() as i32).clamp(vx, (vx + vw - pw).max(vx));
        let py = ((s.panel_y * d_scale).round() as i32).clamp(vy, (vy + vh - ph).max(vy));
        SetWindowPos(hwnd, HWND_TOPMOST, px, py, pw, ph, SWP_NOACTIVATE);
    } else {
        let mut cur = RECT::default();
        GetWindowRect(hwnd, &mut cur);
        let cx = cur.left.clamp(vx, (vx + vw - pw).max(vx));
        let cy = cur.top.clamp(vy, (vy + vh - ph).max(vy));
        if (cur.right - cur.left) != pw || (cur.bottom - cur.top) != ph || cx != cur.left || cy != cur.top {
            SetWindowPos(hwnd, HWND_TOPMOST, cx, cy, pw, ph, SWP_NOACTIVATE);
        }
    }
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);

    let scr = GetDC(null_mut());
    if surf.ensure(scr, pw, ph) {
        if let Some(gp) = mk_gp(surf) {
            let g = gp.0;
            GdipGraphicsClear(g, 0x00000000);
            let sc = d_scale as f32;
            let fw = pw as f32;
            let fh = ph as f32;
            let rad = 9.0 * sc;
            let head_h = HEAD_H * sc;
            let tabs_h = TABS_H * sc;
            let ctrl_h = CTRL_H * sc;
            let pad = 11.0 * sc;

            // Solid opaque panel base (zero transparency)
            fill_rr(g, C_BG, 0.5, 0.5, fw - 1.0, fh - 1.0, rad);
            GdipSetClipRect(g, 0.0, 0.0, fw, head_h + tabs_h, 0);
            fill_rr(g, C_HEAD, 0.5, 0.5, fw - 1.0, head_h + tabs_h + rad, rad);
            GdipResetClip(g);
            GdipSetClipRect(g, 0.0, 0.0, fw, 2.5 * sc, 0);
            fill_rr(g, if s.enabled { C_GREEN } else { C_SLATE }, 0.5, 0.5, fw - 1.0, 10.0 * sc, rad);
            GdipResetClip(g);
            line(g, C_BORDER, 1.0, 0.0, head_h, fw, head_h);
            line(g, C_BORDER, 1.0, 0.0, head_h + tabs_h, fw, head_h + tabs_h);
            stroke_rr(g, C_BORDER, 1.0, 0.5, 0.5, fw - 1.0, fh - 1.0, rad);

            // Header logo + title + turn + eval + Kill & Close icon buttons
            draw_unchess_logo(g, pad, (head_h - 22.0 * sc) / 2.0, 22.0 * sc, s.enabled);
            text(g, "UnChess", 13.0 * sc, true, C_TEXT_W, pad + 26.0 * sc, 0.0, 62.0 * sc, head_h, 0);
            let turn_lbl = if !s.enabled { "Paused" } else if s.my_turn { "Your turn" } else { "Opp turn" };
            let turn_col = if !s.enabled { C_TEXT_M } else if s.my_turn { C_GREEN_HI } else { C_ORANGE };
            text(g, turn_lbl, 10.2 * sc, true, turn_col, pad + 88.0 * sc, 0.0, 56.0 * sc, head_h, 0);

            let b = compute_hits(s, fw, sc, fh);
            if s.enabled && !s.head_eval.is_empty() {
                let ec = if s.head_eval.starts_with('+') || s.head_eval.starts_with('M') { C_GREEN_HI }
                    else if s.head_eval.starts_with('-') { C_RED } else { C_TEXT_S };
                fill_rr(g, C_CARD, b.kill.x - 55.0 * sc, (head_h - 20.0 * sc) / 2.0, 50.0 * sc, 20.0 * sc, 4.0 * sc);
                text(g, &s.head_eval, 10.8 * sc, true, ec, b.kill.x - 55.0 * sc, (head_h - 20.0 * sc) / 2.0, 50.0 * sc, 20.0 * sc, 1);
            }
            // Kill UnChess button (power icon)
            if hover == Hit::Kill {
                fill_rr(g, C_ON_R_BG, b.kill.x, b.kill.y, b.kill.width, b.kill.height, 5.0 * sc);
            }
            draw_icon_power(g, b.kill.x + b.kill.width / 2.0, b.kill.y + b.kill.height / 2.0, 5.2 * sc, if hover == Hit::Kill { C_RED } else { C_TEXT_M }, 1.6 * sc);

            // Hide panel button (X icon)
            if hover == Hit::Close {
                fill_rr(g, C_BTN_HOV, b.close.x, b.close.y, b.close.width, b.close.height, 5.0 * sc);
            }
            draw_icon_close(g, b.close.x + b.close.width / 2.0, b.close.y + b.close.height / 2.0, 4.4 * sc, if hover == Hit::Close { C_TEXT_W } else { C_TEXT_M }, 1.6 * sc);

            // 4-tab bar with crisp vector icons
            let tab_defs = [
                (0u8, "Home", Hit::TabHome),
                (1u8, "Chess", Hit::TabChess),
                (2u8, "Cheats", Hit::TabCheats),
                (3u8, "Mods", Hit::TabMods),
            ];
            for (i, (idx, lbl, h)) in tab_defs.iter().enumerate() {
                let rc = b.tabs[i];
                let active = s.active_tab == *idx;
                if active {
                    fill_rr(g, C_ON_G_BG, rc.x + 4.0 * sc, rc.y + 4.0 * sc, rc.width - 8.0 * sc, rc.height - 8.0 * sc, 5.0 * sc);
                }
                let col = if active { C_GREEN_HI } else if hover == *h { C_TEXT_P } else { C_TEXT_M };
                let icx = rc.x + 16.0 * sc;
                let icy = rc.y + rc.height / 2.0;
                match *idx {
                    0 => draw_icon_home(g, icx, icy, 5.2 * sc, col, 1.3 * sc),
                    1 => draw_icon_chess(g, icx, icy, 5.2 * sc, col),
                    2 => draw_icon_bolt(g, icx, icy, 5.2 * sc, col),
                    _ => draw_icon_mods(g, icx, icy, 5.2 * sc, col, 1.3 * sc),
                }
                text(g, lbl, 9.8 * sc, active, col, rc.x + 24.0 * sc, rc.y, rc.width - 26.0 * sc, rc.height, 0);
                if active {
                    line(g, C_GREEN, 2.0 * sc, rc.x + 10.0 * sc, rc.y + rc.height - 1.5 * sc, rc.x + rc.width - 10.0 * sc, rc.y + rc.height - 1.5 * sc);
                }
            }

            let body_top = head_h + tabs_h;
            if s.active_tab == 0 {
                let bg = if s.enabled { C_GREEN } else if hover == Hit::HeroToggle { C_BTN_HOV } else { C_BTN };
                let bd = if s.enabled { C_GREEN_SH } else { C_BORDER };
                fill_rr(g, bg, b.hero.x, b.hero.y, b.hero.width, b.hero.height, 6.0 * sc);
                stroke_rr(g, bd, 1.0, b.hero.x, b.hero.y, b.hero.width, b.hero.height, 6.0 * sc);
                let htxt = if s.enabled { "Active \u{2014} Pause" } else { "Paused \u{2014} Enable" };
                text(g, htxt, 11.2 * sc, true, if s.enabled { C_TEXT_W } else { C_TEXT_S }, b.hero.x, b.hero.y, b.hero.width, b.hero.height, 1);

                let cy = b.hero.y + b.hero.height + 9.0 * sc;
                fill_rr(g, C_CARD, pad, cy, fw - pad * 2.0, 52.0 * sc, 6.0 * sc);
                stroke_rr(g, C_BORDER, 1.0, pad, cy, fw - pad * 2.0, 52.0 * sc, 6.0 * sc);
                let site_lbl = if s.site.is_empty() { "Idle" } else { s.site.as_str() };
                for (ri, k, v, vc) in [
                    (0, "Site", site_lbl, C_TEXT_P),
                    (1, "Version", &format!("v{CURRENT_VERSION} (nightly)"), C_TEXT_S),
                    (2, "Stealth", if s.hide_shot || s.hide_rec { "Capture-Hidden" } else { "Visible" }, if s.hide_shot || s.hide_rec { C_GREEN_HI } else { C_ORANGE }),
                ] {
                    let ry = cy + 3.0 * sc + ri as f32 * 15.5 * sc;
                    text(g, k, 9.5 * sc, false, C_TEXT_M, pad + 9.0 * sc, ry, 80.0 * sc, 15.0 * sc, 0);
                    text(g, v, 9.5 * sc, true, vc, pad + 90.0 * sc, ry, fw - pad * 2.0 - 99.0 * sc, 15.0 * sc, 2);
                }

                // Preview button + Check For Update button
                fill_rr(g, if s.preview_open { C_ON_G_BG } else if hover == Hit::PreviewToggle { C_BTN_HOV } else { C_BTN }, b.preview_btn.x, b.preview_btn.y, b.preview_btn.width, b.preview_btn.height, 5.0 * sc);
                stroke_rr(g, if s.preview_open { C_ON_G_BD } else { C_BORDER }, 1.0, b.preview_btn.x, b.preview_btn.y, b.preview_btn.width, b.preview_btn.height, 5.0 * sc);
                draw_icon_eye(g, b.preview_btn.x + 14.0 * sc, b.preview_btn.y + b.preview_btn.height / 2.0, 5.5 * sc, if s.preview_open { C_GREEN_HI } else { C_TEXT_S }, 1.3 * sc, false);
                text(g, "Preview", 10.0 * sc, true, if s.preview_open { C_GREEN_HI } else { C_TEXT_P }, b.preview_btn.x + 22.0 * sc, b.preview_btn.y, b.preview_btn.width - 26.0 * sc, b.preview_btn.height, 1);

                fill_rr(g, if hover == Hit::CheckUpdate { C_BTN_HOV } else { C_BTN }, b.check_update.x, b.check_update.y, b.check_update.width, b.check_update.height, 5.0 * sc);
                stroke_rr(g, if s.update_busy { C_CYAN } else { C_BORDER }, 1.0, b.check_update.x, b.check_update.y, b.check_update.width, b.check_update.height, 5.0 * sc);
                text(g, if s.update_busy { "Checking\u{2026}" } else { "Check For Update" }, 10.0 * sc, true, if s.update_busy { C_CYAN } else { C_TEXT_P }, b.check_update.x, b.check_update.y, b.check_update.width, b.check_update.height, 1);

                text(g, &s.update_status, 9.0 * sc, false, C_TEXT_M, pad, b.check_update.y + b.check_update.height + 5.0 * sc, fw - pad * 2.0, 16.0 * sc, 1);

                if s.preview_open {
                    let psz = 122.0 * sc;
                    draw_preview_board(g, (fw - psz) / 2.0, b.check_update.y + b.check_update.height + 24.0 * sc, psz, sc);
                }

                line(g, C_DIV, 1.0, pad, fh - 30.0 * sc, fw - pad, fh - 30.0 * sc);
                text(g, "Made by 7r1ft", 10.5 * sc, true, C_GREEN_HI, pad, fh - 25.0 * sc, fw - pad * 2.0, 18.0 * sc, 1);
            } else if s.active_tab == 1 {
                let bg = if s.move_class { C_ON_G_BG } else if hover == Hit::MoveClassToggle { C_BTN_HOV } else { C_BTN };
                let bd = if s.move_class { C_ON_G_BD } else { C_BORDER };
                fill_rr(g, bg, b.move_class.x, b.move_class.y, b.move_class.width, b.move_class.height, 5.0 * sc);
                stroke_rr(g, bd, 1.0, b.move_class.x, b.move_class.y, b.move_class.width, b.move_class.height, 5.0 * sc);
                text(g, if s.move_class { "Move Classification: ON" } else { "Move Classification: OFF" }, 10.8 * sc, true, if s.move_class { C_GREEN_HI } else { C_TEXT_S }, b.move_class.x, b.move_class.y, b.move_class.width, b.move_class.height, 1);

                let sy = b.move_class.y + b.move_class.height + 8.0 * sc;
                text(g, &format!("{} \u{00B7} {} \u{00B7} {}", s.my_color, s.phase, s.material), 9.8 * sc, false, C_TEXT_S, pad, sy, 190.0 * sc, 16.0 * sc, 0);
                text(g, &format!("{}% acc", s.accuracy), 10.2 * sc, true, C_GREEN_HI, pad + 190.0 * sc, sy, fw - pad * 2.0 - 190.0 * sc, 16.0 * sc, 2);

                let ab_y = sy + 19.0 * sc;
                fill_rr(g, C_TRACK, pad, ab_y, fw - pad * 2.0, 4.5 * sc, 2.0 * sc);
                fill_rr(g, C_GREEN, pad, ab_y, (fw - pad * 2.0) * (s.accuracy.clamp(0, 100) as f32 / 100.0), 4.5 * sc, 2.0 * sc);

                let chip_y = ab_y + 10.0 * sc;
                let items = [
                    ("!!", s.counts.brilliant, C_CYAN),
                    ("!", s.counts.great, C_BLUE),
                    ("\u{2605}", s.counts.best, C_GREEN),
                    ("B", s.counts.book, C_BOOK),
                    ("\u{2713}", s.counts.good, 0xFF96AF8B),
                    ("?!", s.counts.inaccuracy, C_YELLOW),
                    ("?", s.counts.mistake, C_ORANGE),
                    ("??", s.counts.blunder, C_RED),
                ];
                let cw = (fw - pad * 2.0 - 7.0 * 3.0 * sc) / 8.0;
                for (i, (sym, cnt, col)) in items.iter().enumerate() {
                    let cx = pad + i as f32 * (cw + 3.0 * sc);
                    fill_rr(g, C_CARD, cx, chip_y, cw, 30.0 * sc, 4.0 * sc);
                    text(g, sym, 8.8 * sc, true, *col, cx, chip_y + 2.0 * sc, cw, 13.0 * sc, 1);
                    text(g, &cnt.to_string(), 9.0 * sc, true, C_TEXT_P, cx, chip_y + 14.0 * sc, cw, 14.0 * sc, 1);
                }
                fill_rr(g, if hover == Hit::ResetStats { C_BTN_HOV } else { C_BTN }, b.reset_stats.x, b.reset_stats.y, b.reset_stats.width, b.reset_stats.height, 4.0 * sc);
                stroke_rr(g, C_BORDER, 1.0, b.reset_stats.x, b.reset_stats.y, b.reset_stats.width, b.reset_stats.height, 4.0 * sc);
                text(g, "Reset Stats", 10.0 * sc, true, C_TEXT_S, b.reset_stats.x, b.reset_stats.y, b.reset_stats.width, b.reset_stats.height, 1);
            } else if s.active_tab == 3 {
                // Mods filter bar
                let fdefs = [
                    (ModFilter::All, Hit::ModFilterAll),
                    (ModFilter::Chess, Hit::ModFilterChess),
                    (ModFilter::Lichess, Hit::ModFilterLichess),
                    (ModFilter::Duolingo, Hit::ModFilterDuolingo),
                ];
                for (i, (fl, h)) in fdefs.iter().enumerate() {
                    let rc = b.mod_filters[i];
                    let on = s.mod_filter == *fl;
                    fill_rr(g, if on { C_ON_G_BG } else if hover == *h { C_BTN_HOV } else { C_BTN }, rc.x, rc.y, rc.width, rc.height, 4.0 * sc);
                    stroke_rr(g, if on { C_ON_G_BD } else { C_BORDER }, 1.0, rc.x, rc.y, rc.width, rc.height, 4.0 * sc);
                    text(g, fl.label(), 9.2 * sc, true, if on { C_GREEN_HI } else { C_TEXT_S }, rc.x, rc.y, rc.width, rc.height, 1);
                }
                // Mod cards
                let mut my = body_top + 34.0 * sc;
                for (idx, tog_r, cfg_r, del_r) in &b.mod_rows {
                    let m = &s.mods[*idx];
                    fill_rr(g, C_CARD, pad, my, fw - pad * 2.0, 42.0 * sc, 5.0 * sc);
                    stroke_rr(g, if m.enabled { C_ON_G_BD } else { C_BORDER }, 1.0, pad, my, fw - pad * 2.0, 42.0 * sc, 5.0 * sc);
                    text(g, &m.name, 10.2 * sc, true, if m.enabled { C_TEXT_W } else { C_TEXT_P }, pad + 8.0 * sc, my + 4.0 * sc, tog_r.x - pad - 12.0 * sc, 16.0 * sc, 0);
                    let sub = format!("{}: {}", m.cfg_label, m.cfg_value);
                    text(g, &sub, 8.6 * sc, false, C_TEXT_M, pad + 8.0 * sc, my + 21.0 * sc, tog_r.x - pad - 12.0 * sc, 15.0 * sc, 0);
                    // Toggle pill
                    fill_rr(g, if m.enabled { C_GREEN } else { C_TRACK }, tog_r.x, tog_r.y, tog_r.width, tog_r.height, 9.0 * sc);
                    let kx = if m.enabled { tog_r.x + tog_r.width - 15.0 * sc } else { tog_r.x + 3.0 * sc };
                    fill_circle(g, C_TEXT_W, kx, tog_r.y + 3.0 * sc, 12.0 * sc, 12.0 * sc);
                    // Config gear icon
                    fill_rr(g, if hover == Hit::ModConfig(*idx) { C_BTN_HOV } else { C_BTN }, cfg_r.x, cfg_r.y, cfg_r.width, cfg_r.height, 4.0 * sc);
                    draw_icon_gear(g, cfg_r.x + cfg_r.width / 2.0, cfg_r.y + cfg_r.height / 2.0, 5.0 * sc, C_TEXT_S, 1.3 * sc);
                    // Delete trash icon
                    fill_rr(g, if hover == Hit::ModDelete(*idx) { C_ON_R_BG } else { C_BTN }, del_r.x, del_r.y, del_r.width, del_r.height, 4.0 * sc);
                    draw_icon_trash(g, del_r.x + del_r.width / 2.0, del_r.y + del_r.height / 2.0, 4.8 * sc, if hover == Hit::ModDelete(*idx) { C_RED } else { C_TEXT_M }, 1.3 * sc);
                    my += 48.0 * sc;
                }
                // + Add JS Mod button
                fill_rr(g, if hover == Hit::ModAdd { C_BTN_HOV } else { C_BTN }, b.mod_add.x, b.mod_add.y, b.mod_add.width, b.mod_add.height, 5.0 * sc);
                stroke_rr(g, C_BORDER, 1.0, b.mod_add.x, b.mod_add.y, b.mod_add.width, b.mod_add.height, 5.0 * sc);
                text(g, "+ Add JS Mod (.js)", 9.8 * sc, true, C_GREEN_HI, b.mod_add.x, b.mod_add.y, b.mod_add.width, b.mod_add.height, 1);
            } else if s.picker_open {
                for (cat, lbl, rc, h) in [
                    (Category::Gambit, "Gambit (20)", b.pk_gambit, Hit::PkGambit),
                    (Category::Defense, "Defense (20)", b.pk_defense, Hit::PkDefense),
                    (Category::Strategy, "Strategy (20)", b.pk_strategy, Hit::PkStrategy),
                ] {
                    let on = s.book_cat == cat;
                    fill_rr(g, if on { C_ON_G_BG } else if hover == h { C_BTN_HOV } else { C_BTN }, rc.x, rc.y, rc.width, rc.height, 4.0 * sc);
                    stroke_rr(g, if on { C_ON_G_BD } else { C_BORDER }, 1.0, rc.x, rc.y, rc.width, rc.height, 4.0 * sc);
                    text(g, lbl, 9.5 * sc, true, if on { C_GREEN_HI } else { C_TEXT_S }, rc.x, rc.y, rc.width, rc.height, 1);
                }
                let auto_on = s.book_cat == Category::Auto;
                fill_rr(g, if auto_on { C_ON_G_BG } else if hover == Hit::PkAuto { C_BTN_HOV } else { C_BTN }, b.pk_auto.x, b.pk_auto.y, b.pk_auto.width, b.pk_auto.height, 4.0 * sc);
                stroke_rr(g, if auto_on { C_ON_G_BD } else { C_BORDER }, 1.0, b.pk_auto.x, b.pk_auto.y, b.pk_auto.width, b.pk_auto.height, 4.0 * sc);
                text(g, "Engine Best (No Book Override)", 9.5 * sc, true, if auto_on { C_GREEN_HI } else { C_TEXT_S }, b.pk_auto.x, b.pk_auto.y, b.pk_auto.width, b.pk_auto.height, 1);
                let items = openings::list(s.book_cat);
                for i in 0..20 {
                    let on = s.book_cat != Category::Auto && s.book_idx == i;
                    let rc = b.pk_items[i];
                    fill_rr(g, if on { C_ON_G_BG } else if hover == Hit::PkItem(i) { C_BTN_HOV } else { C_BTN }, rc.x, rc.y, rc.width, rc.height, 3.0 * sc);
                    stroke_rr(g, if on { C_ON_G_BD } else { C_BORDER }, 1.0, rc.x, rc.y, rc.width, rc.height, 3.0 * sc);
                    text(g, items[i].name, 8.8 * sc, on, if on { C_GREEN_HI } else { C_TEXT_P }, rc.x + 4.0 * sc, rc.y, rc.width - 8.0 * sc, rc.height, 0);
                }
            } else {
                // Cheats tab — crisp icon toggle cards
                for (on, lbl, rc, h, obg, obd, otx, kind) in [
                    (s.show_opp, "Opp Arrows", b.opp, Hit::OppToggle, C_ON_O_BG, C_ON_O_BD, C_ORANGE, 0),
                    (s.show_arrows, "Arrows", b.arrows, Hit::ArrowsToggle, C_ON_G_BG, C_ON_G_BD, C_GREEN_HI, 1),
                    (s.hide_shot, "Hide Shot", b.shot, Hit::HideShot, C_ON_R_BG, C_ON_R_BD, C_RED, 2),
                    (s.hide_rec, "Hide Rec", b.rec, Hit::HideRec, C_ON_R_BG, C_ON_R_BD, C_RED, 3),
                ] {
                    fill_rr(g, if on { obg } else if hover == h { C_BTN_HOV } else { C_BTN }, rc.x, rc.y, rc.width, rc.height, 5.0 * sc);
                    stroke_rr(g, if on { obd } else { C_BORDER }, 1.0, rc.x, rc.y, rc.width, rc.height, 5.0 * sc);
                    let ic = if on { otx } else { C_TEXT_M };
                    match kind {
                        0 | 1 => draw_icon_arrow_diag(g, rc.x + 13.0 * sc, rc.y + rc.height / 2.0, 4.8 * sc, ic, 1.4 * sc),
                        _ => draw_icon_eye(g, rc.x + 13.0 * sc, rc.y + rc.height / 2.0, 5.2 * sc, ic, 1.3 * sc, on),
                    }
                    text(g, lbl, 9.6 * sc, true, if on { otx } else { C_TEXT_S }, rc.x + 22.0 * sc, rc.y, rc.width - 36.0 * sc, rc.height, 0);
                    fill_circle(g, if on { otx } else { 0xFF5A5853 }, rc.x + rc.width - 11.0 * sc, rc.y + rc.height / 2.0 - 3.0 * sc, 6.0 * sc, 6.0 * sc);
                }

                let mut y = body_top + ctrl_h + 3.0 * sc;
                line(g, C_DIV, 1.0, 0.0, y, fw, y);
                if s.show_eval {
                    let bar_h = 4.5 * sc;
                    fill_rr(g, 0xFF191815, 0.0, y, fw, bar_h, 0.0);
                    let w_pct = (s.eval_white_pct / 100.0).clamp(0.03, 0.97) as f32;
                    fill_rr(g, 0xFFEEEED2, 0.0, y, fw * w_pct, bar_h, 0.0);
                    line(g, C_GREEN, 1.0, fw * 0.5, y, fw * 0.5, y + bar_h);
                    y += bar_h + 3.0 * sc;
                }
                if !s.opp_notify.is_empty() && s.enabled {
                    fill_rr(g, C_ON_O_BG, pad, y + 2.0 * sc, fw - pad * 2.0, 21.0 * sc, 4.0 * sc);
                    text(g, &s.opp_notify, 9.5 * sc, true, C_ORANGE, pad + 7.0 * sc, y + 2.0 * sc, fw - pad * 2.0 - 14.0 * sc, 21.0 * sc, 0);
                    y += 26.0 * sc;
                }
                if !s.enabled || s.rows.is_empty() {
                    let msg = if !s.enabled { "Cheats paused \u{2014} enable in Home tab" } else if s.status.is_empty() { "Analysing position\u{2026}" } else { &s.status };
                    text(g, msg, 10.2 * sc, false, C_TEXT_M, pad, y + 8.0 * sc, fw - pad * 2.0, 22.0 * sc, 0);
                } else {
                    text(g, &s.subtitle, 8.8 * sc, true, C_TEXT_M, pad, y + 3.0 * sc, 150.0 * sc, 14.0 * sc, 0);
                    text(g, "WIN %", 8.8 * sc, true, C_TEXT_M, fw - pad - 50.0 * sc, y + 3.0 * sc, 50.0 * sc, 14.0 * sc, 2);
                    y += 18.0 * sc;
                    for r in &s.rows {
                        let has_pv = s.show_pv && !r.pv.is_empty();
                        let rh = if has_pv { 43.0 * sc } else { 29.0 * sc };
                        fill_rr(g, if r.best { C_ON_G_BG } else { C_CARD }, pad - 2.0 * sc, y + 1.5 * sc, fw - pad * 2.0 + 4.0 * sc, rh - 3.0 * sc, 5.0 * sc);
                        if r.best {
                            stroke_rr(g, C_ON_G_BD, 1.0, pad - 2.0 * sc, y + 1.5 * sc, fw - pad * 2.0 + 4.0 * sc, rh - 3.0 * sc, 5.0 * sc);
                        }
                        fill_rr(g, if r.best { C_GREEN } else { C_BTN_HOV }, pad + 3.0 * sc, y + 5.0 * sc, 16.0 * sc, 15.0 * sc, 3.0 * sc);
                        text(g, &format!("{}", r.rank), 9.0 * sc, true, if r.best { C_TEXT_W } else { C_TEXT_S }, pad + 3.0 * sc, y + 5.0 * sc, 16.0 * sc, 15.0 * sc, 1);
                        text(g, &r.mv, 12.0 * sc, true, if r.best { C_GREEN_HI } else { C_TEXT_P }, pad + 24.0 * sc, y + 3.0 * sc, 118.0 * sc, 18.0 * sc, 0);
                        text(g, &r.eval, 10.5 * sc, true, C_TEXT_S, fw - pad - 92.0 * sc, y + 3.0 * sc, 50.0 * sc, 18.0 * sc, 2);
                        text(g, &r.pct, 10.5 * sc, true, C_TEXT_P, fw - pad - 40.0 * sc, y + 3.0 * sc, 36.0 * sc, 18.0 * sc, 2);
                        let p_val = r.pct.trim_end_matches('%').parse::<f32>().unwrap_or(50.0).clamp(0.0, 100.0) / 100.0;
                        fill_rr(g, C_TRACK, pad + 24.0 * sc, y + 22.0 * sc, fw - pad * 2.0 - 28.0 * sc, 2.5 * sc, 1.0 * sc);
                        fill_rr(g, if r.best { C_GREEN } else { C_SLATE }, pad + 24.0 * sc, y + 22.0 * sc, (fw - pad * 2.0 - 28.0 * sc) * p_val, 2.5 * sc, 1.0 * sc);
                        if has_pv {
                            text(g, &r.pv, 8.8 * sc, false, C_TEXT_M, pad + 24.0 * sc, y + 25.0 * sc, fw - pad * 2.0 - 28.0 * sc, 14.0 * sc, 0);
                        }
                        y += rh;
                    }
                }

                let fy = b.best.y - 6.0 * sc;
                line(g, C_DIV, 1.0, 0.0, fy, fw, fy);
                let h_lbl = if s.human_elo == 0 { "Engine".into() } else { format!("Human {}", s.human_elo) };
                let d_lbl = format!("D:{}", s.depth);
                let p_lbl = format!("{} \u{25BE}", openings::label(s.book_cat, s.book_idx));
                for (on, lbl, rc, h) in [
                    (s.best_only, "Best", b.best, Hit::BestOnly),
                    (s.show_pv, "PV", b.pv, Hit::Pv),
                    (s.show_eval, "Eval", b.eval, Hit::EvalBar),
                    (false, d_lbl.as_str(), b.depth, Hit::Depth),
                    (false, "FEN", b.fen, Hit::CopyFen),
                    (s.human_elo > 0, h_lbl.as_str(), b.human, Hit::Human),
                    (s.book_cat != Category::Auto, p_lbl.as_str(), b.picker, Hit::PickerBtn),
                ] {
                    fill_rr(g, if on { C_ON_G_BG } else if hover == h { C_BTN_HOV } else { C_BTN }, rc.x, rc.y, rc.width, rc.height, 4.0 * sc);
                    stroke_rr(g, if on { C_ON_G_BD } else { C_BORDER }, 1.0, rc.x, rc.y, rc.width, rc.height, 4.0 * sc);
                    text(g, lbl, 9.2 * sc, true, if on { C_GREEN_HI } else { C_TEXT_S }, rc.x, rc.y, rc.width, rc.height, 1);
                }
                if !s.note.is_empty() {
                    text(g, &s.note, 9.4 * sc, false, C_TEXT_M, pad, b.human.y + b.human.height + 4.0 * sc, fw - pad * 2.0, 16.0 * sc, 0);
                }
            }
        }
        present(hwnd, surf.dc, scr, pw, ph);
    }
    ReleaseDC(null_mut(), scr);
}

pub unsafe fn render_fab(surf: &mut Surface, hwnd: HWND, s: &UiState, d_scale: f64, hover: bool, show_ok: bool, moved: bool) {
    let sz = (FAB_SZ as f64 * d_scale).round() as i32;
    if !show_ok || !s.fab_visible || sz <= 0 {
        ShowWindow(hwnd, SW_HIDE);
        return;
    }
    let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    if !moved {
        let fx = ((s.fab_x * d_scale).round() as i32).clamp(vx, (vx + vw - sz).max(vx));
        let fy = ((s.fab_y * d_scale).round() as i32).clamp(vy, (vy + vh - sz).max(vy));
        SetWindowPos(hwnd, HWND_TOPMOST, fx, fy, sz, sz, SWP_NOACTIVATE);
    } else {
        let mut cur = RECT::default();
        GetWindowRect(hwnd, &mut cur);
        if (cur.right - cur.left) != sz || (cur.bottom - cur.top) != sz {
            SetWindowPos(hwnd, HWND_TOPMOST, cur.left, cur.top, sz, sz, SWP_NOACTIVATE);
        }
    }
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    let scr = GetDC(null_mut());
    if surf.ensure(scr, sz, sz) {
        if let Some(gp) = mk_gp(surf) {
            let g = gp.0;
            GdipGraphicsClear(g, 0x00000000);
            let fsz = sz as f32;
            let sc = d_scale as f32;
            fill_rr(g, if hover { C_BTN_HOV } else { C_HEAD }, 1.0, 1.0, fsz - 2.0, fsz - 2.0, 11.0 * sc);
            stroke_rr(g, if s.enabled && s.visible { C_GREEN } else { C_BORDER }, 1.6 * sc, 1.0, 1.0, fsz - 2.0, fsz - 2.0, 11.0 * sc);
            draw_unchess_logo(g, fsz * 0.20, fsz * 0.16, fsz * 0.60, s.enabled);
        }
        present(hwnd, surf.dc, scr, sz, sz);
    }
    ReleaseDC(null_mut(), scr);
}
