#![windows_subsystem = "windows"]

mod book;
mod engine;
mod http;
mod json;
mod model;
mod win32;

use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use model::{parse_state, Arrow, OverlayState};
use win32::*;

const PORT: u16 = 47821;
const TOKEN: &str = "unchess-local";
const STALE_MS: u64 = 15000;

const PANEL_W: f32 = 286.0;
const HEAD_H: f32 = 38.0;
const TABS_H: f32 = 28.0;
const CTRL_H: f32 = 56.0;
const CLOSE_SZ: f32 = 24.0;
const FAB_SZ: f32 = 38.0;

// Exact Chess.com dark palette (ARGB)
const C_PANEL_BG: u32 = 0xFA262522;
const C_HEAD_BG: u32 = 0xFF21201D;
const C_INSET_BG: u32 = 0xFF21201D;
const C_BORDER: u32 = 0xFF3D3B37;
const C_DIVIDER: u32 = 0xFF33312E;
const C_BTN_BG: u32 = 0xFF33312E;
const C_BTN_HOVER: u32 = 0xFF3D3B37;
const C_TRACK: u32 = 0xFF383633;

const C_GREEN: u32 = 0xFF81B64C;
const C_GREEN_BRIGHT: u32 = 0xFFA3D160;
const C_GREEN_SHADOW: u32 = 0xFF4E7837;
const C_BLUE: u32 = 0xFF5B9BD5;
const C_SLATE: u32 = 0xFF989795;
const C_RED: u32 = 0xFFE0524F;
const C_ORANGE: u32 = 0xFFE69F45;

const C_TEXT: u32 = 0xEBFFFFFF;
const C_TEXT_PURE: u32 = 0xFFFFFFFF;
const C_TEXT_MUTED: u32 = 0xFF989795;
const C_TEXT_FAINT: u32 = 0xFF787774;

fn argb_alpha(rgb: u32, a: u8) -> u32 {
    ((a as u32) << 24) | (rgb & 0x00FFFFFF)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HoverTarget {
    None,
    Close,
    TabHome,
    TabChess,
    TabCheats,
    HeroToggle,
    MoveClassToggle,
    ResetStatsBtn,
    OpponentToggle,
    ArrowsToggle,
    HideShotToggle,
    HideRecToggle,
    BestOnlyPill,
    PvPill,
    EvalBarPill,
    DepthPill,
    HumanPill,
    BookPickerBtn,
    BookPickerAuto,
    BookPickerCatGambit,
    BookPickerCatDefense,
    BookPickerCatStrategy,
    BookPickerItem(usize),
    CopyFenPill,
}

struct Surface {
    dib: HBITMAP,
    dc: HDC,
    bits: *mut c_void,
    w: i32,
    h: i32,
}

unsafe impl Send for Surface {}

impl Surface {
    fn new() -> Self {
        Self { dib: null_mut(), dc: null_mut(), bits: null_mut(), w: 0, h: 0 }
    }
    fn ensure(&mut self, screen: HDC, w: i32, h: i32) -> bool {
        if w <= 0 || h <= 0 {
            return false;
        }
        if !self.dib.is_null() && self.w == w && self.h == h {
            return true;
        }
        self.release();
        unsafe {
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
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
                return false;
            }
            let dc = CreateCompatibleDC(screen);
            if dc.is_null() {
                DeleteObject(dib);
                return false;
            }
            SelectObject(dc, dib);
            self.dib = dib;
            self.dc = dc;
            self.bits = bits;
            self.w = w;
            self.h = h;
            true
        }
    }
    fn release(&mut self) {
        unsafe {
            if !self.dib.is_null() {
                DeleteObject(self.dib);
            }
            if !self.dc.is_null() {
                DeleteDC(self.dc);
            }
        }
        self.dib = null_mut();
        self.dc = null_mut();
        self.bits = null_mut();
        self.w = 0;
        self.h = 0;
    }
}

struct AppState {
    arrows_hwnd: HWND,
    panel_hwnd: HWND,
    fab_hwnd: HWND,
    arrows_surf: Surface,
    panel_surf: Surface,
    fab_surf: Surface,
    state: OverlayState,
    rendered_rev: u64,
    scale: f64,
    browser_fg: bool,
    panel_moved: bool,
    fab_moved: bool,
    fab_dragging: bool,
    fab_drag_moved: bool,
    fab_drag_start: POINT,
    fab_drag_origin: POINT,
    fab_hover: bool,
    hover: HoverTarget,
    lock_tab: Option<String>,
    pending_tab: String,
    pending_toggle_enabled: bool,
    pending_toggle_opp: bool,
    pending_toggle_arrows: bool,
    pending_toggle_shot: bool,
    pending_toggle_rec: bool,
    pending_toggle_vis: bool,
    pending_toggle_mc: bool,
    pending_reset_stats: bool,
    applied_exclusion: Option<bool>,
}

unsafe impl Send for AppState {}

#[derive(Clone, Copy)]
struct BoardRect {
    x: i32,
    y: i32,
    cell: i32,
}

fn sq_to_screen_center(sq: u8, b: &BoardRect, flipped: bool) -> (f64, f64) {
    let f = (sq % 8) as i32;
    let r = (sq / 8) as i32;
    let col = if flipped { 7 - f } else { f };
    let row = if flipped { r } else { 7 - r };
    let cx = b.x as f64 + (col as f64 + 0.5) * (b.cell as f64);
    let cy = b.y as f64 + (row as f64 + 0.5) * (b.cell as f64);
    (cx, cy)
}

struct ExtDomState {
    rect: BoardRect,
    board: engine::Board,
    my_color: engine::Color,
    last_move: Option<engine::Move>,
    coach_blocked: bool,
}

static APP: OnceLock<Mutex<AppState>> = OnceLock::new();
static EXT_DOM: OnceLock<Mutex<Option<ExtDomState>>> = OnceLock::new();
static CAPTURE_VISIBLE: AtomicBool = AtomicBool::new(false);
static LAST_POST: AtomicU64 = AtomicU64::new(0);
static LAST_EXT_POST: AtomicU64 = AtomicU64::new(0);
static LAST_DOM_POST: AtomicU64 = AtomicU64::new(0);

fn ext_dom() -> &'static Mutex<Option<ExtDomState>> {
    EXT_DOM.get_or_init(|| Mutex::new(None))
}

thread_local! {
    static UI_SURFACES: std::cell::RefCell<(Surface, Surface, Surface)> =
        std::cell::RefCell::new((Surface::new(), Surface::new(), Surface::new()));
}

fn app() -> &'static Mutex<AppState> {
    APP.get_or_init(|| {
        Mutex::new(AppState {
            arrows_hwnd: null_mut(),
            panel_hwnd: null_mut(),
            fab_hwnd: null_mut(),
            arrows_surf: Surface::new(),
            panel_surf: Surface::new(),
            fab_surf: Surface::new(),
            state: OverlayState::default(),
            rendered_rev: u64::MAX,
            scale: 1.0,
            browser_fg: true,
            panel_moved: false,
            fab_moved: false,
            fab_dragging: false,
            fab_drag_moved: false,
            fab_drag_start: POINT::default(),
            fab_drag_origin: POINT::default(),
            fab_hover: false,
            hover: HoverTarget::None,
            lock_tab: None,
            pending_tab: String::new(),
            pending_toggle_enabled: false,
            pending_toggle_opp: false,
            pending_toggle_arrows: false,
            pending_toggle_shot: false,
            pending_toggle_rec: false,
            pending_toggle_vis: false,
            pending_toggle_mc: false,
            pending_reset_stats: false,
            applied_exclusion: None,
        })
    })
}

fn active_scale(s: &OverlayState, fallback: f64) -> f64 {
    if (s.dpr - 1.0).abs() > 0.01 && s.dpr > 0.25 && s.dpr <= 6.0 { s.dpr } else { fallback }
}

fn panel_height_css(s: &OverlayState) -> f32 {
    let mut h = HEAD_H + TABS_H;
    if s.active_tab == "home" {
        return h + 150.0;
    }
    if s.active_tab == "chess" {
        return h + 104.0;
    }
    if s.book_picker_open {
        // 3 category tabs + Auto button + 10x2 grid (20 items)
        return h + 30.0 + 26.0 + 10.0 * 23.0 + 12.0;
    }
    h += CTRL_H;
    if !s.opp_notify.is_empty() && s.enabled {
        h += 24.0;
    }
    if !s.enabled || s.rows.is_empty() {
        h += 36.0;
    } else {
        if s.show_eval_bar {
            h += 12.0;
        }
        h += 24.0;
        for r in &s.rows {
            h += if !s.show_pv || r.continuation.is_empty() { 38.0 } else { 52.0 };
        }
        h += 4.0;
    }
    h += 52.0; // filter pills + strategy row
    if !s.note.is_empty() {
        h += 36.0;
    }
    h + 8.0
}

/* ---------- GDI+ drawing helpers ---------- */

struct GpGraphics(*mut c_void, *mut c_void);
impl Drop for GpGraphics {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                GdipDeleteGraphics(self.0);
            }
            if !self.1.is_null() {
                GdipDisposeImage(self.1);
            }
        }
    }
}

fn create_graphics(surf: &Surface) -> Option<GpGraphics> {
    if surf.bits.is_null() || surf.w <= 0 || surf.h <= 0 {
        return None;
    }
    unsafe {
        const PIXEL_FORMAT_32BPP_PARGB: i32 = 0xE200B;
        let mut bmp: *mut c_void = null_mut();
        if GdipCreateBitmapFromScan0(surf.w, surf.h, surf.w * 4, PIXEL_FORMAT_32BPP_PARGB, surf.bits, &mut bmp) != 0
            || bmp.is_null()
        {
            return None;
        }
        let mut g: *mut c_void = null_mut();
        if GdipGetImageGraphicsContext(bmp, &mut g) != 0 || g.is_null() {
            GdipDisposeImage(bmp);
            return None;
        }
        GdipSetSmoothingMode(g, 4); // SmoothingModeAntiAlias
        GdipSetTextRenderingHint(g, 4); // TextRenderingHintAntiAliasGridFit
        Some(GpGraphics(g, bmp))
    }
}

fn fill_rect(g: *mut c_void, color: u32, x: f32, y: f32, w: f32, h: f32) {
    unsafe {
        let mut b: *mut c_void = null_mut();
        if GdipCreateSolidFill(color, &mut b) == 0 && !b.is_null() {
            GdipFillRectangle(g, b, x, y, w, h);
            GdipDeleteBrush(b);
        }
    }
}

fn draw_rect(g: *mut c_void, color: u32, width: f32, x: f32, y: f32, w: f32, h: f32) {
    unsafe {
        let mut p: *mut c_void = null_mut();
        if GdipCreatePen1(color, width, 2, &mut p) == 0 && !p.is_null() {
            GdipDrawRectangle(g, p, x, y, w, h);
            GdipDeletePen(p);
        }
    }
}

fn make_round_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    unsafe {
        let mut path: *mut c_void = null_mut();
        if GdipCreatePath(0, &mut path) != 0 || path.is_null() {
            return null_mut();
        }
        let d = (r * 2.0).min(w).min(h);
        if d <= 0.5 {
            GdipAddPathLine(path, x, y, x + w, y);
            GdipAddPathLine(path, x + w, y, x + w, y + h);
            GdipAddPathLine(path, x + w, y + h, x, y + h);
            GdipClosePathFigure(path);
            return path;
        }
        GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
        path
    }
}

fn fill_round_rect(g: *mut c_void, color: u32, x: f32, y: f32, w: f32, h: f32, r: f32) {
    unsafe {
        let path = make_round_path(x, y, w, h, r);
        if path.is_null() { return; }
        let mut b: *mut c_void = null_mut();
        if GdipCreateSolidFill(color, &mut b) == 0 && !b.is_null() {
            GdipFillPath(g, b, path);
            GdipDeleteBrush(b);
        }
        GdipDeletePath(path);
    }
}

fn draw_round_rect(g: *mut c_void, color: u32, width: f32, x: f32, y: f32, w: f32, h: f32, r: f32) {
    unsafe {
        let path = make_round_path(x, y, w, h, r);
        if path.is_null() { return; }
        let mut p: *mut c_void = null_mut();
        if GdipCreatePen1(color, width, 2, &mut p) == 0 && !p.is_null() {
            GdipDrawPath(g, p, path);
            GdipDeletePen(p);
        }
        GdipDeletePath(path);
    }
}

fn draw_line(g: *mut c_void, color: u32, width: f32, x1: f32, y1: f32, x2: f32, y2: f32) {
    unsafe {
        let mut p: *mut c_void = null_mut();
        if GdipCreatePen1(color, width, 2, &mut p) == 0 && !p.is_null() {
            GdipDrawLine(g, p, x1, y1, x2, y2);
            GdipDeletePen(p);
        }
    }
}

fn fill_ellipse(g: *mut c_void, color: u32, x: f32, y: f32, w: f32, h: f32) {
    unsafe {
        let mut b: *mut c_void = null_mut();
        if GdipCreateSolidFill(color, &mut b) == 0 && !b.is_null() {
            GdipFillEllipse(g, b, x, y, w, h);
            GdipDeleteBrush(b);
        }
    }
}

fn draw_ellipse(g: *mut c_void, color: u32, width: f32, x: f32, y: f32, w: f32, h: f32) {
    unsafe {
        let mut p: *mut c_void = null_mut();
        if GdipCreatePen1(color, width, 2, &mut p) == 0 && !p.is_null() {
            GdipDrawEllipse(g, p, x, y, w, h);
            GdipDeletePen(p);
        }
    }
}

fn draw_text(
    g: *mut c_void,
    text: &str,
    size: f32,
    bold: bool,
    color: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    align: i32, // 0=left, 1=center, 2=right
    wrap: bool,
) {
    if text.is_empty() || w <= 0.0 || h <= 0.0 {
        return;
    }
    unsafe {
        let fam_name = wide("Segoe UI");
        let mut fam: *mut c_void = null_mut();
        if GdipCreateFontFamilyFromName(fam_name.as_ptr(), null_mut(), &mut fam) != 0 || fam.is_null() {
            return;
        }
        let mut font: *mut c_void = null_mut();
        let style = if bold { 1 } else { 0 };
        if GdipCreateFont(fam, size, style, 2, &mut font) == 0 && !font.is_null() {
            let mut fmt: *mut c_void = null_mut();
            if GdipCreateStringFormat(0, 0, &mut fmt) == 0 && !fmt.is_null() {
                GdipSetStringFormatAlign(fmt, align);
                GdipSetStringFormatLineAlign(fmt, 1); // center vertically
                if !wrap {
                    GdipSetStringFormatFlags(fmt, 0x1000); // StringFormatFlagsNoWrap
                }
                let mut brush: *mut c_void = null_mut();
                if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
                    let wtxt: Vec<u16> = text.encode_utf16().collect();
                    let rect = RectF { x, y, width: w, height: h };
                    GdipDrawString(g, wtxt.as_ptr(), wtxt.len() as i32, font, &rect, fmt, brush);
                    GdipDeleteBrush(brush);
                }
                GdipDeleteStringFormat(fmt);
            }
            GdipDeleteFont(font);
        }
        GdipDeleteFontFamily(fam);
    }
}

fn draw_arrow(g: *mut c_void, a: &Arrow, scale: f64, ox: i32, oy: i32) {
    let x1 = (a.x1 * scale) as f32 - ox as f32;
    let y1 = (a.y1 * scale) as f32 - oy as f32;
    let x2 = (a.x2 * scale) as f32 - ox as f32;
    let y2 = (a.y2 * scale) as f32 - oy as f32;
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.0 {
        return;
    }

    let alpha = ((a.opacity.clamp(0.0, 1.0)) * 255.0).round() as u8;
    let col = argb_alpha(a.color, alpha);
    let stroke = (a.width * scale).max(1.5) as f32;
    let head_len = (stroke * 3.1).max(9.0);
    let head_half = (stroke * 1.65).max(4.5);
    let ux = dx / len;
    let uy = dy / len;
    let nx = x2 - ux * head_len;
    let ny = y2 - uy * head_len;

    unsafe {
        let mut pen: *mut c_void = null_mut();
        if GdipCreatePen1(col, stroke, 2, &mut pen) == 0 && !pen.is_null() {
            GdipSetPenStartCap(pen, 2); // LineCapRound
            GdipSetPenEndCap(pen, 2);
            GdipSetPenLineJoin(pen, 2);
            GdipDrawLine(g, pen, x1, y1, nx, ny);
            GdipDeletePen(pen);
        }

        let mut path: *mut c_void = null_mut();
        if GdipCreatePath(0, &mut path) == 0 && !path.is_null() {
            GdipStartPathFigure(path);
            GdipAddPathLine(path, x2, y2, nx - uy * head_half, ny + ux * head_half);
            GdipAddPathLine(path, nx - uy * head_half, ny + ux * head_half, nx + uy * head_half, ny - ux * head_half);
            GdipClosePathFigure(path);
            let mut b: *mut c_void = null_mut();
            if GdipCreateSolidFill(col, &mut b) == 0 && !b.is_null() {
                GdipFillPath(g, b, path);
                GdipDeleteBrush(b);
            }
            GdipDeletePath(path);
        }
    }
}

fn draw_move_badge(g: *mut c_void, b: &model::MoveBadge, scale: f64, ox: i32, oy: i32) {
    if !b.active {
        return;
    }
    let cx = (b.x * scale) as f32 - ox as f32;
    let cy = (b.y * scale) as f32 - oy as f32;
    let r = (b.radius * scale) as f32;
    let col = argb_alpha(b.color, 255);
    fill_ellipse(g, col, cx - r, cy - r, r * 2.0, r * 2.0);
    draw_ellipse(g, 0xF5FFFFFF, (1.8 * scale as f32).max(1.5), cx - r, cy - r, r * 2.0, r * 2.0);

    if b.key == "best" {
        unsafe {
            let mut path: *mut c_void = null_mut();
            if GdipCreatePath(0, &mut path) == 0 && !path.is_null() {
                let mut pts = [(0.0f32, 0.0f32); 10];
                for i in 0..10 {
                    let ang = (std::f32::consts::PI / 5.0) * (i as f32) - std::f32::consts::FRAC_PI_2;
                    let rad = if i % 2 == 0 { r * 0.62 } else { r * 0.27 };
                    pts[i] = (cx + ang.cos() * rad, cy + ang.sin() * rad);
                }
                GdipStartPathFigure(path);
                for i in 0..10 {
                    let next = pts[(i + 1) % 10];
                    GdipAddPathLine(path, pts[i].0, pts[i].1, next.0, next.1);
                }
                GdipClosePathFigure(path);
                let mut br: *mut c_void = null_mut();
                if GdipCreateSolidFill(C_TEXT_PURE, &mut br) == 0 && !br.is_null() {
                    GdipFillPath(g, br, path);
                    GdipDeleteBrush(br);
                }
                GdipDeletePath(path);
            }
        }
    } else if b.key == "excellent" || b.key == "good" {
        unsafe {
            let mut pen: *mut c_void = null_mut();
            if GdipCreatePen1(C_TEXT_PURE, (r * 0.22).max(1.6), 2, &mut pen) == 0 && !pen.is_null() {
                GdipSetPenStartCap(pen, 2);
                GdipSetPenEndCap(pen, 2);
                GdipDrawLine(g, pen, cx - r * 0.40, cy + r * 0.02, cx - r * 0.12, cy + r * 0.34);
                GdipDrawLine(g, pen, cx - r * 0.12, cy + r * 0.34, cx + r * 0.44, cy - r * 0.30);
                GdipDeletePen(pen);
            }
        }
    } else {
        let fsz = r * if b.symbol.len() > 1 { 0.92 } else { 1.15 };
        draw_text(g, &b.symbol, fsz, true, C_TEXT_PURE, cx - r, cy - r, r * 2.0, r * 2.0, 1, false);
    }
}

/* ---------- rendering ---------- */

fn present_layered(hwnd: HWND, dc: HDC, screen: HDC, w: i32, h: i32) {
    unsafe {
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA,
        };
        let src = POINT { x: 0, y: 0 };
        let sz = SIZE { cx: w, cy: h };
        UpdateLayeredWindow(hwnd, screen, null_mut(), &sz, dc, &src, 0, &blend, ULW_ALPHA);
    }
}

fn rank_color(rank: i32, my_turn: bool) -> u32 {
    if !my_turn {
        match rank {
            1 => C_RED,
            2 => C_ORANGE,
            _ => C_SLATE,
        }
    } else {
        match rank {
            1 => C_GREEN,
            2 => C_BLUE,
            _ => C_SLATE,
        }
    }
}

fn eval_color(ev: &str) -> u32 {
    if ev.starts_with('+') { C_GREEN_BRIGHT }
    else if ev.starts_with('-') || ev.starts_with('\u{2212}') { C_RED }
    else { C_TEXT }
}

struct Buttons {
    close: RectF,
    tab_home: RectF,
    tab_chess: RectF,
    tab_cheats: RectF,
    hero: RectF,
    move_class: RectF,
    reset_stats: RectF,
    opp: RectF,
    arrows: RectF,
    shot: RectF,
    rec: RectF,
    pill_best: RectF,
    pill_pv: RectF,
    pill_eval: RectF,
    pill_depth: RectF,
    pill_human: RectF,
    pill_picker: RectF,
    pill_fen: RectF,
    pk_auto: RectF,
    pk_gambit: RectF,
    pk_defense: RectF,
    pk_strategy: RectF,
    pk_items: [RectF; 20],
}

fn compute_buttons(fw: f32, sc: f32, fh: f32, has_note: bool) -> Buttons {
    let head_h = HEAD_H * sc;
    let tabs_h = TABS_H * sc;
    let ctrl_h = CTRL_H * sc;
    let close_sz = CLOSE_SZ * sc;
    let pad = 10.0 * sc;

    let close = RectF {
        x: fw - close_sz - 8.0 * sc,
        y: (head_h - close_sz) / 2.0,
        width: close_sz,
        height: close_sz,
    };
    let tab_w = fw / 3.0;
    let tab_home = RectF { x: 0.0, y: head_h, width: tab_w, height: tabs_h };
    let tab_chess = RectF { x: tab_w, y: head_h, width: tab_w, height: tabs_h };
    let tab_cheats = RectF { x: tab_w * 2.0, y: head_h, width: tab_w, height: tabs_h };

    let body_top = head_h + tabs_h;
    let hero = RectF { x: pad, y: body_top + 10.0 * sc, width: fw - pad * 2.0, height: 34.0 * sc };

    let gap_x = 6.0 * sc;
    let gap_y = 5.0 * sc;
    let btn_w = (fw - pad * 2.0 - gap_x) / 2.0;

    let move_class = RectF { x: pad, y: body_top + 10.0 * sc, width: btn_w, height: 24.0 * sc };
    let reset_stats = RectF { x: pad + btn_w + gap_x, y: body_top + 10.0 * sc, width: btn_w, height: 24.0 * sc };

    let btn_h = 21.0 * sc;
    let top_y = body_top + (ctrl_h - btn_h * 2.0 - gap_y) / 2.0;
    let bot_y = top_y + btn_h + gap_y;

    let pill_y = fh - (if has_note { 36.0 * sc } else { 0.0 }) - 52.0 * sc;
    let pill_y2 = pill_y + 24.0 * sc;
    let pill_h = 20.0 * sc;
    let p_gap = 4.0 * sc;
    let pw = (fw - pad * 2.0 - p_gap * 4.0) / 5.0;
    let half_w = (fw - pad * 2.0 - p_gap) / 2.0;

    // Opening picker grid geometry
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
        pk_items[i] = RectF {
            x: pad + col * (iw + 5.0 * sc),
            y: body_top + 58.0 * sc + row * 23.0 * sc,
            width: iw,
            height: 20.0 * sc,
        };
    }

    Buttons {
        close,
        tab_home,
        tab_chess,
        tab_cheats,
        hero,
        move_class,
        reset_stats,
        opp: RectF { x: pad, y: top_y, width: btn_w, height: btn_h },
        arrows: RectF { x: pad + btn_w + gap_x, y: top_y, width: btn_w, height: btn_h },
        shot: RectF { x: pad, y: bot_y, width: btn_w, height: btn_h },
        rec: RectF { x: pad + btn_w + gap_x, y: bot_y, width: btn_w, height: btn_h },
        pill_best: RectF { x: pad, y: pill_y, width: pw * 1.15, height: pill_h },
        pill_pv: RectF { x: pad + pw * 1.15 + p_gap, y: pill_y, width: pw * 0.75, height: pill_h },
        pill_eval: RectF { x: pad + pw * 1.90 + p_gap * 2.0, y: pill_y, width: pw * 1.05, height: pill_h },
        pill_depth: RectF { x: pad + pw * 2.95 + p_gap * 3.0, y: pill_y, width: pw * 1.05, height: pill_h },
        pill_fen: RectF { x: pad + pw * 4.00 + p_gap * 4.0, y: pill_y, width: pw, height: pill_h },
        pill_human: RectF { x: pad, y: pill_y2, width: half_w * 0.65, height: pill_h },
        pill_picker: RectF { x: pad + half_w * 0.65 + p_gap, y: pill_y2, width: (fw - pad * 2.0) - half_w * 0.65 - p_gap, height: pill_h },
        pk_auto,
        pk_gambit,
        pk_defense,
        pk_strategy,
        pk_items,
    }
}

fn in_rect(r: &RectF, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height
}

fn update_affinity_locked(st: &mut AppState) {
    let want = st.state.hide_screenshot || st.state.hide_record;
    if st.applied_exclusion == Some(want) {
        return;
    }
    st.applied_exclusion = Some(want);
    let aff = if CAPTURE_VISIBLE.load(Ordering::Relaxed) || !want {
        WDA_NONE
    } else {
        WDA_EXCLUDEFROMCAPTURE
    };
    unsafe {
        for hwnd in [st.arrows_hwnd, st.panel_hwnd, st.fab_hwnd] {
            if !hwnd.is_null() {
                if SetWindowDisplayAffinity(hwnd, aff) == 0 && aff == WDA_EXCLUDEFROMCAPTURE {
                    SetWindowDisplayAffinity(hwnd, WDA_MONITOR);
                }
            }
        }
    }
}

fn render_all(force: bool) {
    let (s, d_scale, hover, fab_hover, browser_fg, panel_moved, fab_moved, arrows_hwnd, panel_hwnd, fab_hwnd) = {
        let mut st = app().lock().unwrap();
        if !force && st.rendered_rev == st.state.revision {
            return;
        }
        update_affinity_locked(&mut st);
        st.rendered_rev = st.state.revision;
        (
            st.state.clone(),
            active_scale(&st.state, st.scale),
            st.hover,
            st.fab_hover,
            st.browser_fg,
            st.panel_moved,
            st.fab_moved,
            st.arrows_hwnd,
            st.panel_hwnd,
            st.fab_hwnd,
        )
    };
    let sc = d_scale as f32;

    unsafe {
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);

        // 1. Arrows + MoveBadge window
        let has_arrows = browser_fg && ((s.enabled && !s.arrows.is_empty()) || s.move_badge.active);
        if !has_arrows {
            ShowWindow(arrows_hwnd, SW_HIDE);
        } else if vw > 0 && vh > 0 {
            let mut cur = RECT::default();
            GetWindowRect(arrows_hwnd, &mut cur);
            if cur.left != vx || cur.top != vy || (cur.right - cur.left) != vw || (cur.bottom - cur.top) != vh {
                SetWindowPos(arrows_hwnd, HWND_TOPMOST, vx, vy, vw, vh, SWP_NOACTIVATE);
            }
            ShowWindow(arrows_hwnd, SW_SHOWNOACTIVATE);
            let screen = GetDC(null_mut());
            UI_SURFACES.with(|cell| {
                let mut surfs = cell.borrow_mut();
                if surfs.0.ensure(screen, vw, vh) {
                    if let Some(gp) = create_graphics(&surfs.0) {
                        GdipGraphicsClear(gp.0, 0x00000000);
                        if s.enabled {
                            for a in s.arrows.iter().rev() {
                                draw_arrow(gp.0, a, d_scale, vx, vy);
                            }
                        }
                        if s.move_badge.active {
                            draw_move_badge(gp.0, &s.move_badge, d_scale, vx, vy);
                        }
                    }
                    present_layered(arrows_hwnd, surfs.0.dc, screen, vw, vh);
                }
            });
            ReleaseDC(null_mut(), screen);
        }

        // 2. Panel window
        let pw = (s.panel_width * d_scale).round() as i32;
        let ph = (panel_height_css(&s) as f64 * d_scale).round() as i32;
        if !browser_fg || !s.visible || pw <= 0 || ph <= 0 {
            ShowWindow(panel_hwnd, SW_HIDE);
        } else {
            if !panel_moved {
                let px = ((s.panel_x * d_scale).round() as i32).clamp(vx, (vx + vw - pw).max(vx));
                let py = ((s.panel_y * d_scale).round() as i32).clamp(vy, (vy + vh - ph).max(vy));
                SetWindowPos(panel_hwnd, HWND_TOPMOST, px, py, pw, ph, SWP_NOACTIVATE);
            } else {
                let mut cur = RECT::default();
                GetWindowRect(panel_hwnd, &mut cur);
                let cx = cur.left.clamp(vx, (vx + vw - pw).max(vx));
                let cy = cur.top.clamp(vy, (vy + vh - ph).max(vy));
                if (cur.right - cur.left) != pw || (cur.bottom - cur.top) != ph || cx != cur.left || cy != cur.top {
                    SetWindowPos(panel_hwnd, HWND_TOPMOST, cx, cy, pw, ph, SWP_NOACTIVATE);
                }
            }
            ShowWindow(panel_hwnd, SW_SHOWNOACTIVATE);

            let screen = GetDC(null_mut());
            UI_SURFACES.with(|cell| {
                let mut surfs = cell.borrow_mut();
                if surfs.1.ensure(screen, pw, ph) {
                    if let Some(gp) = create_graphics(&surfs.1) {
                    GdipGraphicsClear(gp.0, 0x00000000);
                    let fw = pw as f32;
                    let fh = ph as f32;
                    let rad = 8.0 * sc;
                    let head_h = HEAD_H * sc;
                    let tabs_h = TABS_H * sc;
                    let ctrl_h = CTRL_H * sc;
                    let pad = 10.0 * sc;

                    fill_round_rect(gp.0, C_PANEL_BG, 0.5, 0.5, fw - 1.0, fh - 1.0, rad);

                    // Header + tabs background clipped to top
                    GdipSetClipRect(gp.0, 0.0, 0.0, fw, head_h + tabs_h, 0);
                    fill_round_rect(gp.0, C_HEAD_BG, 0.5, 0.5, fw - 1.0, head_h + tabs_h + rad, rad);
                    GdipResetClip(gp.0);

                    draw_line(gp.0, C_BORDER, 1.0, 0.0, head_h, fw, head_h);
                    draw_line(gp.0, C_BORDER, 1.0, 0.0, head_h + tabs_h, fw, head_h + tabs_h);
                    draw_round_rect(gp.0, C_BORDER, 1.0, 0.5, 0.5, fw - 1.0, fh - 1.0, rad);

                    // Status dot + title + turn + eval + close
                    let dot_col = if !s.enabled { C_SLATE } else if s.my_turn { C_GREEN } else { C_ORANGE };
                    let r_dot = 3.5 * sc;
                    fill_ellipse(gp.0, dot_col, pad, head_h / 2.0 - r_dot, r_dot * 2.0, r_dot * 2.0);
                    draw_text(gp.0, "UnChess", 13.0 * sc, true, C_TEXT_PURE, pad + 13.0 * sc, 0.0, 62.0 * sc, head_h, 0, false);

                    let turn_lbl = if !s.enabled { "Paused" } else if s.my_turn { "Your turn" } else { "Opp turn" };
                    let turn_col = if !s.enabled { C_TEXT_MUTED } else if s.my_turn { C_GREEN_BRIGHT } else { C_ORANGE };
                    draw_text(gp.0, turn_lbl, 11.0 * sc, false, turn_col, pad + 75.0 * sc, 0.0, 74.0 * sc, head_h, 0, false);

                    let btns = compute_buttons(fw, sc, fh, !s.note.is_empty());
                    if s.enabled && !s.head_eval.is_empty() {
                        draw_text(
                            gp.0,
                            &s.head_eval,
                            12.5 * sc,
                            true,
                            eval_color(&s.head_eval),
                            fw - 96.0 * sc,
                            0.0,
                            btns.close.x - (fw - 96.0 * sc) - 4.0 * sc,
                            head_h,
                            2,
                            false,
                        );
                    }

                    if hover == HoverTarget::Close {
                        fill_round_rect(gp.0, C_BTN_HOVER, btns.close.x, btns.close.y, btns.close.width, btns.close.height, 4.0 * sc);
                    }
                    draw_text(
                        gp.0,
                        "\u{00D7}",
                        15.0 * sc,
                        false,
                        if hover == HoverTarget::Close { C_TEXT_PURE } else { C_TEXT_MUTED },
                        btns.close.x,
                        btns.close.y,
                        btns.close.width,
                        btns.close.height,
                        1,
                        false,
                    );

                    // 3 Tabs: Home | Chess | Cheats
                    for (rect, lbl, id, ht) in [
                        (btns.tab_home, "Home", "home", HoverTarget::TabHome),
                        (btns.tab_chess, "Chess", "chess", HoverTarget::TabChess),
                        (btns.tab_cheats, "Cheats", "cheats", HoverTarget::TabCheats),
                    ] {
                        let active = s.active_tab == id;
                        let is_h = hover == ht;
                        if active || is_h {
                            fill_rect(gp.0, if active { C_PANEL_BG } else { C_BTN_BG }, rect.x, rect.y, rect.width, rect.height);
                        }
                        if active {
                            fill_rect(gp.0, C_GREEN, rect.x, rect.y + rect.height - 2.0 * sc, rect.width, 2.0 * sc);
                        }
                        draw_text(
                            gp.0,
                            lbl,
                            11.5 * sc,
                            true,
                            if active || is_h { C_TEXT_PURE } else { C_TEXT_MUTED },
                            rect.x,
                            rect.y,
                            rect.width,
                            rect.height,
                            1,
                            false,
                        );
                    }

                    let draw_toggle = |r: &RectF, on: bool, accent: u32, lbl: &str, is_h: bool| {
                        let bg = if on { argb_alpha(accent, if is_h { 62 } else { 42 }) } else if is_h { C_BTN_HOVER } else { C_BTN_BG };
                        let bd = if on { argb_alpha(accent, 120) } else { C_BORDER };
                        fill_round_rect(gp.0, bg, r.x, r.y, r.width, r.height, 5.0 * sc);
                        draw_round_rect(gp.0, bd, 1.0, r.x, r.y, r.width, r.height, 5.0 * sc);
                        draw_text(gp.0, lbl, 10.5 * sc, true, if on { accent } else { C_TEXT_MUTED }, r.x, r.y, r.width, r.height, 1, false);
                    };

                    let mut y = head_h + tabs_h;

                    if s.active_tab == "home" {
                        // Chess.com 3D beveled green hero button
                        let hbg = if s.enabled {
                            if hover == HoverTarget::HeroToggle { 0xFF95CC5E } else { C_GREEN }
                        } else if hover == HoverTarget::HeroToggle {
                            C_BTN_HOVER
                        } else {
                            C_BTN_BG
                        };
                        if s.enabled {
                            fill_round_rect(gp.0, C_GREEN_SHADOW, btns.hero.x, btns.hero.y + 3.0 * sc, btns.hero.width, btns.hero.height, 6.0 * sc);
                        }
                        fill_round_rect(gp.0, hbg, btns.hero.x, btns.hero.y, btns.hero.width, btns.hero.height, 6.0 * sc);
                        draw_text(
                            gp.0,
                            if s.enabled { "\u{25CF} Cheats Active \u{2014} Click to Disable" } else { "\u{25CB} Cheats Off \u{2014} Click to Enable" },
                            11.5 * sc,
                            true,
                            if s.enabled { C_TEXT_PURE } else { C_TEXT_MUTED },
                            btns.hero.x,
                            btns.hero.y,
                            btns.hero.width,
                            btns.hero.height,
                            1,
                            false,
                        );

                        let grid_top = y + 54.0 * sc;
                        let bw = (fw - pad * 2.0 - 6.0 * sc) / 2.0;
                        let bh = 30.0 * sc;
                        let stats = [
                            (pad, grid_top, "Mode", "Capture-Hidden"),
                            (pad + bw + 6.0 * sc, grid_top, "You Play", s.my_color_label.as_str()),
                            (pad, grid_top + bh + 5.0 * sc, "Phase", s.phase_label.as_str()),
                            (pad + bw + 6.0 * sc, grid_top + bh + 5.0 * sc, "Material", s.material_label.as_str()),
                        ];
                        for (sx, sy, k, v) in stats {
                            fill_round_rect(gp.0, C_INSET_BG, sx, sy, bw, bh, 5.0 * sc);
                            draw_round_rect(gp.0, C_BORDER, 1.0, sx, sy, bw, bh, 5.0 * sc);
                            draw_text(gp.0, k, 9.5 * sc, false, C_TEXT_MUTED, sx + 7.0 * sc, sy + 2.0 * sc, bw - 10.0 * sc, 12.0 * sc, 0, false);
                            draw_text(gp.0, v, 11.5 * sc, true, C_TEXT_PURE, sx + 7.0 * sc, sy + 13.0 * sc, bw - 10.0 * sc, 15.0 * sc, 0, false);
                        }
                        draw_line(gp.0, C_BORDER, 1.0, pad, fh - 28.0 * sc, fw - pad, fh - 28.0 * sc);
                        draw_text(gp.0, "Made by 7ryzx", 11.0 * sc, true, C_GREEN_BRIGHT, pad, fh - 26.0 * sc, fw - pad * 2.0, 20.0 * sc, 1, false);
                    } else if s.active_tab == "chess" {
                        draw_toggle(
                            &btns.move_class,
                            s.move_class_enabled && !s.coach_blocked,
                            C_GREEN_BRIGHT,
                            if s.coach_blocked { "Coach Blocked" } else if s.move_class_enabled { "Move Class: ON" } else { "Move Class: OFF" },
                            hover == HoverTarget::MoveClassToggle,
                        );
                        draw_toggle(&btns.reset_stats, false, C_SLATE, "Reset Stats", hover == HoverTarget::ResetStatsBtn);
                        let msg = if s.coach_blocked {
                            "Move classification disabled in Play with Coach."
                        } else {
                            "Badge renders beside the moved piece on the board."
                        };
                        draw_text(gp.0, msg, 11.0 * sc, false, C_TEXT_MUTED, pad, y + 40.0 * sc, fw - pad * 2.0, 32.0 * sc, 0, true);
                        let acc = format!("Session Accuracy: {}%", s.accuracy);
                        draw_text(gp.0, &acc, 11.5 * sc, true, C_GREEN_BRIGHT, pad, y + 74.0 * sc, fw - pad * 2.0, 22.0 * sc, 0, false);
                    } else if s.book_picker_open {
                        // Visual 1-click Opening Picker Grid
                        let draw_pill = |r: &RectF, on: bool, lbl: &str, is_h: bool| {
                            let bg = if on { argb_alpha(C_GREEN, if is_h { 64 } else { 44 }) } else if is_h { C_BTN_HOVER } else { C_BTN_BG };
                            let bd = if on { argb_alpha(C_GREEN, 130) } else { C_BORDER };
                            fill_round_rect(gp.0, bg, r.x, r.y, r.width, r.height, 4.0 * sc);
                            draw_round_rect(gp.0, bd, 1.0, r.x, r.y, r.width, r.height, 4.0 * sc);
                            draw_text(gp.0, lbl, 9.5 * sc, true, if on { C_GREEN_BRIGHT } else { C_TEXT_PURE }, r.x, r.y, r.width, r.height, 1, false);
                        };
                        let cat_show = if s.book_cat == book::BookCategory::Auto { book::BookCategory::Gambit } else { s.book_cat };
                        draw_pill(&btns.pk_gambit, cat_show == book::BookCategory::Gambit, "Gambits", hover == HoverTarget::BookPickerCatGambit);
                        draw_pill(&btns.pk_defense, cat_show == book::BookCategory::Defense, "Defenses", hover == HoverTarget::BookPickerCatDefense);
                        draw_pill(&btns.pk_strategy, cat_show == book::BookCategory::Strategy, "Strategies", hover == HoverTarget::BookPickerCatStrategy);
                        draw_pill(&btns.pk_auto, s.book_cat == book::BookCategory::Auto, "Auto (Engine Best)  \u{2190} Back", hover == HoverTarget::BookPickerAuto);
                        for i in 0..20 {
                            let on = s.book_cat == cat_show && s.book_idx == i;
                            let lbl = book::item_name(cat_show, i);
                            draw_pill(&btns.pk_items[i], on, lbl, hover == HoverTarget::BookPickerItem(i));
                        }
                    } else {
                        // Cheats tab
                        fill_rect(gp.0, C_HEAD_BG, 0.0, y, fw, ctrl_h);
                        draw_line(gp.0, C_BORDER, 1.0, 0.0, y + ctrl_h, fw, y + ctrl_h);
                        draw_toggle(&btns.opp, s.show_opponent_arrows, C_ORANGE, if s.show_opponent_arrows { "Opp Arrows: ON" } else { "Opp Arrows: OFF" }, hover == HoverTarget::OpponentToggle);
                        draw_toggle(&btns.arrows, s.show_arrows, C_GREEN_BRIGHT, if s.show_arrows { "Arrows: ON" } else { "Arrows: OFF" }, hover == HoverTarget::ArrowsToggle);
                        draw_toggle(&btns.shot, s.hide_screenshot, C_GREEN_BRIGHT, if s.hide_screenshot { "Hide Shot: ON" } else { "Hide Shot: OFF" }, hover == HoverTarget::HideShotToggle);
                        draw_toggle(&btns.rec, s.hide_record, C_GREEN_BRIGHT, if s.hide_record { "Hide Rec: ON" } else { "Hide Rec: OFF" }, hover == HoverTarget::HideRecToggle);

                        y += ctrl_h + 8.0 * sc;

                        if !s.opp_notify.is_empty() && s.enabled {
                            fill_round_rect(gp.0, argb_alpha(C_GREEN, 42), pad, y, fw - pad * 2.0, 19.0 * sc, 4.0 * sc);
                            draw_round_rect(gp.0, argb_alpha(C_GREEN, 120), 1.0, pad, y, fw - pad * 2.0, 19.0 * sc, 4.0 * sc);
                            draw_text(gp.0, &s.opp_notify, 10.5 * sc, true, C_GREEN_BRIGHT, pad + 6.0 * sc, y, fw - pad * 2.0 - 12.0 * sc, 19.0 * sc, 1, false);
                            y += 24.0 * sc;
                        }

                        if !s.enabled || s.rows.is_empty() {
                            let msg = if !s.enabled {
                                "Cheats disabled \u{2014} enable in Home tab"
                            } else if s.status_text.is_empty() {
                                "Waiting for move\u{2026}"
                            } else {
                                s.status_text.as_str()
                            };
                            draw_text(gp.0, msg, 11.5 * sc, false, C_TEXT_MUTED, pad, y, fw - pad * 2.0, 24.0 * sc, 0, false);
                        } else {
                            if s.show_eval_bar {
                                let bw = fw - pad * 2.0;
                                let bh = 5.0 * sc;
                                let wp = (s.eval_white_pct.clamp(4.0, 96.0) / 100.0) as f32;
                                fill_rect(gp.0, 0xFF1A1917, pad, y, bw, bh);
                                fill_rect(gp.0, 0xFFEBECD0, pad, y, bw * wp, bh);
                                draw_rect(gp.0, C_BORDER, 1.0, pad, y, bw, bh);
                                y += 12.0 * sc;
                            }

                            let sub = if !s.subtitle.is_empty() { s.subtitle.as_str() } else if s.my_turn { "BEST MOVES" } else { "OPPONENT MOVES" };
                            draw_text(gp.0, sub, 10.0 * sc, true, if s.my_turn { C_TEXT_MUTED } else { C_ORANGE }, pad + 2.0 * sc, y, fw - pad * 2.0 - 44.0 * sc, 14.0 * sc, 0, false);
                            draw_text(gp.0, "WIN %", 10.0 * sc, true, C_TEXT_MUTED, fw - pad - 44.0 * sc, y, 42.0 * sc, 14.0 * sc, 2, false);
                            y += 18.0 * sc;

                            let mut table_h = 0.0f32;
                            for r in &s.rows {
                                table_h += if !s.show_pv || r.continuation.is_empty() { 38.0 } else { 52.0 } * sc;
                            }
                            fill_round_rect(gp.0, C_INSET_BG, pad, y, fw - pad * 2.0, table_h, 6.0 * sc);

                            let mut ry = y;
                            for (idx, r) in s.rows.iter().enumerate() {
                                let has_cont = s.show_pv && !r.continuation.is_empty();
                                let row_h = if has_cont { 52.0 } else { 38.0 } * sc;
                                let accent = rank_color(r.rank, s.my_turn);
                                if r.best {
                                    fill_rect(gp.0, argb_alpha(accent, 28), pad, ry, fw - pad * 2.0, row_h);
                                }
                                if idx > 0 {
                                    draw_line(gp.0, C_DIVIDER, 1.0, pad, ry, fw - pad, ry);
                                }
                                fill_rect(gp.0, accent, pad, ry, 3.0 * sc, row_h);

                                let rstr = format!("{}.", r.rank);
                                draw_text(gp.0, &rstr, 11.0 * sc, true, C_TEXT_MUTED, pad + 6.0 * sc, ry + 4.0 * sc, 16.0 * sc, 18.0 * sc, 2, false);
                                draw_text(
                                    gp.0,
                                    &r.mv,
                                    12.5 * sc,
                                    true,
                                    if r.best && s.my_turn { C_GREEN_BRIGHT } else { C_TEXT_PURE },
                                    pad + 26.0 * sc,
                                    ry + 4.0 * sc,
                                    fw - pad * 2.0 - 112.0 * sc,
                                    18.0 * sc,
                                    0,
                                    false,
                                );
                                draw_text(gp.0, &r.eval, 10.5 * sc, true, eval_color(&r.eval), fw - pad - 86.0 * sc, ry + 4.0 * sc, 44.0 * sc, 18.0 * sc, 2, false);
                                draw_text(gp.0, &r.percent, 11.5 * sc, true, C_TEXT_PURE, fw - pad - 42.0 * sc, ry + 4.0 * sc, 34.0 * sc, 18.0 * sc, 2, false);

                                let pct: f32 = r.percent.trim_end_matches('%').parse::<f32>().unwrap_or(0.0).clamp(0.0, 100.0);
                                let bar_l = pad + 26.0 * sc;
                                let bar_w = fw - pad - 8.0 * sc - bar_l;
                                let bar_y = ry + 26.0 * sc;
                                let bar_h = (2.5 * sc).max(2.0);
                                fill_rect(gp.0, C_TRACK, bar_l, bar_y, bar_w, bar_h);
                                if pct > 1.0 {
                                    fill_rect(gp.0, accent, bar_l, bar_y, bar_w * (pct / 100.0), bar_h);
                                }
                                if has_cont {
                                    draw_text(gp.0, &r.continuation, 10.0 * sc, false, C_TEXT_FAINT, bar_l, ry + 32.0 * sc, bar_w, 16.0 * sc, 0, false);
                                }
                                ry += row_h;
                            }
                            draw_round_rect(gp.0, C_BORDER, 1.0, pad, y, fw - pad * 2.0, table_h, 6.0 * sc);
                            y += table_h + 4.0 * sc;
                        }

                        // Filter & option pills row
                        let draw_pill = |r: &RectF, on: bool, lbl: &str, is_h: bool| {
                            let bg = if on { argb_alpha(C_GREEN, if is_h { 60 } else { 40 }) } else if is_h { C_BTN_HOVER } else { C_BTN_BG };
                            let bd = if on { argb_alpha(C_GREEN, 120) } else { C_BORDER };
                            fill_round_rect(gp.0, bg, r.x, r.y, r.width, r.height, 4.0 * sc);
                            draw_round_rect(gp.0, bd, 1.0, r.x, r.y, r.width, r.height, 4.0 * sc);
                            draw_text(gp.0, lbl, 9.5 * sc, true, if on { C_GREEN_BRIGHT } else { C_TEXT_MUTED }, r.x, r.y, r.width, r.height, 1, false);
                        };
                        let dlbl = format!("D:{}", s.search_depth);
                        draw_pill(&btns.pill_best, s.best_only, "Best", hover == HoverTarget::BestOnlyPill);
                        draw_pill(&btns.pill_pv, s.show_pv, "PV", hover == HoverTarget::PvPill);
                        draw_pill(&btns.pill_eval, s.show_eval_bar, "Eval", hover == HoverTarget::EvalBarPill);
                        draw_pill(&btns.pill_depth, false, &dlbl, hover == HoverTarget::DepthPill);
                        draw_pill(&btns.pill_fen, false, "FEN", hover == HoverTarget::CopyFenPill);
                        let hlbl = if s.human_elo == 0 { "Max".to_string() } else { format!("Human {}", s.human_elo) };
                        draw_pill(&btns.pill_human, s.human_elo > 0, &hlbl, hover == HoverTarget::HumanPill);
                        let is_custom = s.book_cat != book::BookCategory::Auto;
                        let plbl = format!("{} \u{25BE}", book::item_name(s.book_cat, s.book_idx));
                        draw_pill(&btns.pill_picker, is_custom, &plbl, hover == HoverTarget::BookPickerBtn);
                        y = btns.pill_picker.y + btns.pill_picker.height + 4.0 * sc;

                        if !s.note.is_empty() {
                            draw_line(gp.0, C_BORDER, 1.0, pad, y + 2.0 * sc, fw - pad, y + 2.0 * sc);
                            let ncol = if s.note.contains("blunder") || s.note.contains("mistake") {
                                C_RED
                            } else if s.note.contains("inaccuracy") {
                                C_ORANGE
                            } else if s.note.contains("best") {
                                C_GREEN_BRIGHT
                            } else {
                                C_TEXT_MUTED
                            };
                            draw_text(gp.0, &s.note, 11.0 * sc, false, ncol, pad, y + 7.0 * sc, fw - pad * 2.0, fh - y - 12.0 * sc, 0, true);
                        }
                    }
                    }
                    present_layered(panel_hwnd, surfs.1.dc, screen, pw, ph);
                }
            });
            ReleaseDC(null_mut(), screen);
        }

        // Floating rounded square (FAB)
        let fsz = (FAB_SZ as f64 * d_scale).round() as i32;
        if !browser_fg || !s.fab_visible || fsz <= 0 {
            ShowWindow(fab_hwnd, SW_HIDE);
        } else {
            if !fab_moved {
                let fx = ((s.fab_x * d_scale).round() as i32).clamp(vx, (vx + vw - fsz).max(vx));
                let fy = ((s.fab_y * d_scale).round() as i32).clamp(vy, (vy + vh - fsz).max(vy));
                SetWindowPos(fab_hwnd, HWND_TOPMOST, fx, fy, fsz, fsz, SWP_NOACTIVATE);
            }
            ShowWindow(fab_hwnd, SW_SHOWNOACTIVATE);
            let screen = GetDC(null_mut());
            UI_SURFACES.with(|cell| {
                let mut surfs = cell.borrow_mut();
                if surfs.2.ensure(screen, fsz, fsz) {
                    if let Some(gp) = create_graphics(&surfs.2) {
                        GdipGraphicsClear(gp.0, 0x00000000);
                        let fz = fsz as f32;
                        let rad = 10.0 * sc;
                        fill_round_rect(gp.0, if fab_hover { C_BTN_BG } else { C_PANEL_BG }, 1.0, 1.0, fz - 2.0, fz - 2.0, rad);
                        draw_round_rect(gp.0, if s.visible { C_GREEN } else { C_BORDER }, (1.5 * sc).max(1.5), 1.0, 1.0, fz - 2.0, fz - 2.0, rad);
                        draw_text(gp.0, "\u{265E}", 18.0 * sc, true, if s.visible { C_GREEN_BRIGHT } else { C_TEXT_MUTED }, 0.0, 0.0, fz, fz, 1, false);
                    }
                    present_layered(fab_hwnd, surfs.2.dc, screen, fsz, fsz);
                }
            });
            ReleaseDC(null_mut(), screen);
        }
    }
}

/* ---------- window procedures ---------- */

fn hit_test_buttons(hwnd: HWND, x: i32, y: i32) -> HoverTarget {
    let mut rect = RECT::default();
    unsafe { GetClientRect(hwnd, &mut rect); }
    let fw = (rect.right - rect.left) as f32;
    let fh = (rect.bottom - rect.top) as f32;
    let (sc, tab, picker_open, has_note) = {
        let st = app().lock().unwrap();
        (
            active_scale(&st.state, st.scale) as f32,
            st.state.active_tab.clone(),
            st.state.book_picker_open,
            !st.state.note.is_empty(),
        )
    };

    let btns = compute_buttons(fw, sc, fh, has_note);
    let fx = x as f32;
    let fy = y as f32;

    if in_rect(&btns.close, fx, fy) { return HoverTarget::Close; }
    if in_rect(&btns.tab_home, fx, fy) { return HoverTarget::TabHome; }
    if in_rect(&btns.tab_chess, fx, fy) { return HoverTarget::TabChess; }
    if in_rect(&btns.tab_cheats, fx, fy) { return HoverTarget::TabCheats; }

    if tab == "home" {
        if in_rect(&btns.hero, fx, fy) { return HoverTarget::HeroToggle; }
    } else if tab == "chess" {
        if in_rect(&btns.move_class, fx, fy) { return HoverTarget::MoveClassToggle; }
        if in_rect(&btns.reset_stats, fx, fy) { return HoverTarget::ResetStatsBtn; }
    } else if picker_open {
        if in_rect(&btns.pk_gambit, fx, fy) { return HoverTarget::BookPickerCatGambit; }
        if in_rect(&btns.pk_defense, fx, fy) { return HoverTarget::BookPickerCatDefense; }
        if in_rect(&btns.pk_strategy, fx, fy) { return HoverTarget::BookPickerCatStrategy; }
        if in_rect(&btns.pk_auto, fx, fy) { return HoverTarget::BookPickerAuto; }
        for i in 0..20 {
            if in_rect(&btns.pk_items[i], fx, fy) { return HoverTarget::BookPickerItem(i); }
        }
    } else {
        if in_rect(&btns.opp, fx, fy) { return HoverTarget::OpponentToggle; }
        if in_rect(&btns.arrows, fx, fy) { return HoverTarget::ArrowsToggle; }
        if in_rect(&btns.shot, fx, fy) { return HoverTarget::HideShotToggle; }
        if in_rect(&btns.rec, fx, fy) { return HoverTarget::HideRecToggle; }
        if in_rect(&btns.pill_best, fx, fy) { return HoverTarget::BestOnlyPill; }
        if in_rect(&btns.pill_pv, fx, fy) { return HoverTarget::PvPill; }
        if in_rect(&btns.pill_eval, fx, fy) { return HoverTarget::EvalBarPill; }
        if in_rect(&btns.pill_depth, fx, fy) { return HoverTarget::DepthPill; }
        if in_rect(&btns.pill_human, fx, fy) { return HoverTarget::HumanPill; }
        if in_rect(&btns.pill_picker, fx, fy) { return HoverTarget::BookPickerBtn; }
        if in_rect(&btns.pill_fen, fx, fy) { return HoverTarget::CopyFenPill; }
    }
    HoverTarget::None
}

unsafe extern "system" fn panel_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        WM_NCHITTEST => {
            let mut p = POINT {
                x: (lp & 0xFFFF) as i16 as i32,
                y: ((lp >> 16) & 0xFFFF) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut p);
            let sc = {
                let st = app().lock().unwrap();
                active_scale(&st.state, st.scale) as f32
            };
            if (p.y as f32) <= HEAD_H * sc {
                if hit_test_buttons(hwnd, p.x, p.y) == HoverTarget::Close {
                    return HTCLIENT;
                }
                return HTCAPTION;
            }
            HTCLIENT
        }
        WM_MOUSEMOVE => {
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let over = hit_test_buttons(hwnd, x, y);
            let changed = {
                let mut st = app().lock().unwrap();
                if st.hover != over {
                    st.hover = over;
                    true
                } else {
                    false
                }
            };
            if over != HoverTarget::None {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tme);
            }
            if changed {
                render_all(true);
            }
            0
        }
        WM_MOUSELEAVE => {
            let changed = {
                let mut st = app().lock().unwrap();
                if st.hover != HoverTarget::None {
                    st.hover = HoverTarget::None;
                    true
                } else {
                    false
                }
            };
            if changed {
                render_all(true);
            }
            0
        }
        WM_LBUTTONUP => {
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let target = hit_test_buttons(hwnd, x, y);
            if target == HoverTarget::None {
                return 0;
            }
            {
                let mut st = app().lock().unwrap();
                match target {
                    HoverTarget::Close => {
                        st.state.visible = false;
                        st.pending_toggle_vis = !st.pending_toggle_vis;
                    }
                    HoverTarget::TabHome => {
                        st.state.active_tab = "home".into();
                        st.lock_tab = Some("home".into());
                        st.pending_tab = "home".into();
                    }
                    HoverTarget::TabChess => {
                        st.state.active_tab = "chess".into();
                        st.lock_tab = Some("chess".into());
                        st.pending_tab = "chess".into();
                    }
                    HoverTarget::TabCheats => {
                        st.state.active_tab = "cheats".into();
                        st.lock_tab = Some("cheats".into());
                        st.pending_tab = "cheats".into();
                    }
                    HoverTarget::HeroToggle => {
                        st.state.enabled = !st.state.enabled;
                        st.pending_toggle_enabled = !st.pending_toggle_enabled;
                    }
                    HoverTarget::MoveClassToggle => {
                        st.state.move_class_enabled = !st.state.move_class_enabled;
                        st.pending_toggle_mc = !st.pending_toggle_mc;
                    }
                    HoverTarget::ResetStatsBtn => {
                        st.state.accuracy = 100;
                        st.pending_reset_stats = true;
                    }
                    HoverTarget::OpponentToggle => {
                        st.state.show_opponent_arrows = !st.state.show_opponent_arrows;
                        st.pending_toggle_opp = !st.pending_toggle_opp;
                    }
                    HoverTarget::ArrowsToggle => {
                        st.state.show_arrows = !st.state.show_arrows;
                        st.pending_toggle_arrows = !st.pending_toggle_arrows;
                    }
                    HoverTarget::HideShotToggle => {
                        st.state.hide_screenshot = !st.state.hide_screenshot;
                        st.pending_toggle_shot = !st.pending_toggle_shot;
                    }
                    HoverTarget::HideRecToggle => {
                        st.state.hide_record = !st.state.hide_record;
                        st.pending_toggle_rec = !st.pending_toggle_rec;
                    }
                    HoverTarget::BestOnlyPill => {
                        st.state.best_only = !st.state.best_only;
                    }
                    HoverTarget::PvPill => {
                        st.state.show_pv = !st.state.show_pv;
                    }
                    HoverTarget::EvalBarPill => {
                        st.state.show_eval_bar = !st.state.show_eval_bar;
                    }
                    HoverTarget::DepthPill => {
                        st.state.search_depth = match st.state.search_depth {
                            6 => 7,
                            7 => 8,
                            8 => 9,
                            _ => 6,
                        };
                    }
                    HoverTarget::HumanPill => {
                        st.state.human_elo = match st.state.human_elo {
                            0 => 100,
                            100 => 300,
                            300 => 500,
                            500 => 800,
                            800 => 1000,
                            1000 => 1200,
                            1200 => 1600,
                            1600 => 2000,
                            _ => 0,
                        };
                    }
                    HoverTarget::BookPickerBtn => {
                        st.state.book_picker_open = !st.state.book_picker_open;
                    }
                    HoverTarget::BookPickerAuto => {
                        st.state.book_cat = book::BookCategory::Auto;
                        st.state.book_idx = 0;
                        st.state.book_picker_open = false;
                    }
                    HoverTarget::BookPickerCatGambit => {
                        st.state.book_cat = book::BookCategory::Gambit;
                        st.state.book_idx = 0;
                    }
                    HoverTarget::BookPickerCatDefense => {
                        st.state.book_cat = book::BookCategory::Defense;
                        st.state.book_idx = 0;
                    }
                    HoverTarget::BookPickerCatStrategy => {
                        st.state.book_cat = book::BookCategory::Strategy;
                        st.state.book_idx = 0;
                    }
                    HoverTarget::BookPickerItem(i) => {
                        if st.state.book_cat == book::BookCategory::Auto {
                            st.state.book_cat = book::BookCategory::Gambit;
                        }
                        st.state.book_idx = i;
                        st.state.book_picker_open = false;
                    }
                    HoverTarget::CopyFenPill => {
                        let fen = st.state.current_fen.clone();
                        if !fen.is_empty() {
                            copy_to_clipboard(&fen);
                            st.state.note = "FEN copied to clipboard".into();
                        }
                    }
                    HoverTarget::None => {}
                }
                st.hover = HoverTarget::None;
                st.state.revision = st.state.revision.wrapping_add(1);
            }
            render_all(true);
            0
        }
        WM_EXITSIZEMOVE => {
            app().lock().unwrap().panel_moved = true;
            0
        }
        WM_ERASEBKGND => 1,
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn fab_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        WM_LBUTTONDOWN => {
            let mut pt = POINT::default();
            let mut r = RECT::default();
            GetCursorPos(&mut pt);
            GetWindowRect(hwnd, &mut r);
            {
                let mut st = app().lock().unwrap();
                st.fab_dragging = true;
                st.fab_drag_moved = false;
                st.fab_drag_start = pt;
                st.fab_drag_origin = POINT { x: r.left, y: r.top };
            }
            SetCapture(hwnd);
            0
        }
        WM_MOUSEMOVE => {
            let (dragging, need_hover_redraw) = {
                let mut st = app().lock().unwrap();
                if !st.fab_dragging {
                    let changed = !st.fab_hover;
                    if changed {
                        st.fab_hover = true;
                    }
                    (false, changed)
                } else {
                    (true, false)
                }
            };
            if !dragging {
                if need_hover_redraw {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut tme);
                    render_all(true);
                }
                return 0;
            }
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            let move_to = {
                let mut st = app().lock().unwrap();
                let dx = pt.x - st.fab_drag_start.x;
                let dy = pt.y - st.fab_drag_start.y;
                if !st.fab_drag_moved && (dx.abs() > 4 || dy.abs() > 4) {
                    st.fab_drag_moved = true;
                }
                if st.fab_drag_moved {
                    let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
                    let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
                    let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
                    let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
                    let mut r = RECT::default();
                    GetWindowRect(hwnd, &mut r);
                    let w = r.right - r.left;
                    let h = r.bottom - r.top;
                    let nx = (st.fab_drag_origin.x + dx).clamp(vx, (vx + vw - w).max(vx));
                    let ny = (st.fab_drag_origin.y + dy).clamp(vy, (vy + vh - h).max(vy));
                    st.fab_moved = true;
                    Some((nx, ny))
                } else {
                    None
                }
            };
            if let Some((nx, ny)) = move_to {
                SetWindowPos(hwnd, HWND_TOPMOST, nx, ny, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
            }
            0
        }
        WM_MOUSELEAVE => {
            let changed = {
                let mut st = app().lock().unwrap();
                if st.fab_hover {
                    st.fab_hover = false;
                    true
                } else {
                    false
                }
            };
            if changed {
                render_all(true);
            }
            0
        }
        WM_LBUTTONUP => {
            let was_click = {
                let mut st = app().lock().unwrap();
                if st.fab_dragging {
                    st.fab_dragging = false;
                    let click = !st.fab_drag_moved;
                    if click {
                        st.state.visible = !st.state.visible;
                        st.pending_toggle_vis = !st.pending_toggle_vis;
                        st.state.revision = st.state.revision.wrapping_add(1);
                    }
                    Some(click)
                } else {
                    None
                }
            };
            if was_click.is_some() {
                ReleaseCapture();
                if was_click == Some(true) {
                    render_all(true);
                }
            }
            0
        }
        WM_ERASEBKGND => 1,
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn arrows_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        WM_NCHITTEST => HTTRANSPARENT,
        WM_DISPLAYCHANGE => {
            render_all(true);
            0
        }
        WM_TIMER => {
            if wp == 1 {
                let (own, prev_fg) = {
                    let st = app().lock().unwrap();
                    ([st.arrows_hwnd, st.panel_hwnd, st.fab_hwnd], st.browser_fg)
                };
                let fg = CAPTURE_VISIBLE.load(Ordering::Relaxed) || is_browser_foreground(&own);
                if fg != prev_fg {
                    app().lock().unwrap().browser_fg = fg;
                    render_all(true);
                }
                let last_ext = LAST_EXT_POST.load(Ordering::Relaxed);
                let last = LAST_POST.load(Ordering::Relaxed);
                if last_ext != 0 && GetTickCount64().saturating_sub(last) > STALE_MS {
                    let mut st = app().lock().unwrap();
                    if !st.state.arrows.is_empty() || st.state.visible || st.state.fab_visible || st.state.move_badge.active {
                        st.state.arrows.clear();
                        st.state.rows.clear();
                        st.state.note.clear();
                        st.state.opp_notify.clear();
                        st.state.move_badge.active = false;
                        st.state.visible = false;
                        st.state.fab_visible = false;
                        st.state.revision = st.state.revision.wrapping_add(1);
                        drop(st);
                        render_all(true);
                    }
                }
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn handle_http_post(body: &str) -> Option<String> {
    if body == "__GET_STATUS__" {
        let now = unsafe { GetTickCount64() };
        let last_dom = LAST_DOM_POST.load(Ordering::Relaxed);
        let dom_age = if last_dom == 0 { -1i64 } else { now.saturating_sub(last_dom) as i64 };
        let st = app().lock().unwrap();
        let out = format!(
            "{{\"dom_age_ms\":{},\"visible\":{},\"browser_fg\":{},\"fen\":\"{}\",\"rows\":{},\"arrows\":{},\"status\":\"{}\"}}",
            dom_age,
            st.state.visible,
            st.browser_fg,
            st.state.current_fen,
            st.state.rows.len(),
            st.state.arrows.len(),
            st.state.status_text.replace('"', "'")
        );
        return Some(out);
    }
    if let Some(root) = json::parse(body) {
        if root.get("kind").and_then(|v| v.as_str()) == Some("dom_sync") {
            let fen = root.get("fen").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(board) = engine::Board::from_fen(fen) {
                let my_color = match root.get("myColor").and_then(|v| v.as_str()) {
                    Some("b") => engine::Color::Black,
                    _ => engine::Color::White,
                };
                let x = root.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0).round() as i32;
                let y = root.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0).round() as i32;
                let cell = root.get("cell").and_then(|v| v.as_f64()).unwrap_or(64.0).round() as i32;
                let last_move = root.get("lastMove").and_then(|v| v.as_str()).and_then(engine::parse_uci);
                let coach_blocked = root.get("coachBlocked").and_then(|v| v.as_bool()).unwrap_or(false);
                if cell >= 24 {
                    let rect = BoardRect { x, y, cell };
                    *ext_dom().lock().unwrap() = Some(ExtDomState {
                        rect,
                        board,
                        my_color,
                        last_move,
                        coach_blocked,
                    });
                    unsafe {
                        let now = GetTickCount64();
                        LAST_POST.store(now, Ordering::Relaxed);
                        LAST_DOM_POST.store(now, Ordering::Relaxed);
                    }
                    return Some("{\"ok\":true}".into());
                }
            }
            return None;
        }
        if root.get("kind").and_then(|v| v.as_str()) == Some("dom_diag") {
            let has_board = root.get("hasBoard").and_then(|v| v.as_bool()).unwrap_or(false);
            let pcount = root.get("piecesCount").and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
            let msg = if !has_board {
                "Chess.com connected \u{2014} open a game".to_string()
            } else {
                format!("Board detected ({pcount} pieces) \u{2014} waiting\u{2026}")
            };
            let arrows_hwnd = {
                let mut st = app().lock().unwrap();
                if st.state.rows.is_empty() && st.state.status_text != msg {
                    st.state.status_text = msg;
                    st.state.revision = st.state.revision.wrapping_add(1);
                }
                st.arrows_hwnd
            };
            if !arrows_hwnd.is_null() {
                unsafe { PostMessageW(arrows_hwnd, WM_APP + 1, 0, 0); }
            }
            return Some("{\"ok\":true}".into());
        }
    }

    let mut events = Vec::<String>::new();
    let arrows_hwnd;
    let parsed_ok;
    {
        let mut st = app().lock().unwrap();
        let lock = st.lock_tab.clone();
        if let Some(next) = parse_state(body, &st.state, lock.as_deref()) {
            // Release tab lock once the extension confirms the locked tab
            if let Some(ref lk) = st.lock_tab {
                if let Some(v) = json::parse(body).and_then(|r| r.get("activeTab").and_then(|t| t.as_str()).map(|s| s.to_string())) {
                    if v == *lk {
                        st.lock_tab = None;
                    }
                }
            }
            st.state = next;
            parsed_ok = true;
        } else {
            parsed_ok = false;
        }

        if st.pending_toggle_enabled { events.push("toggleEnabled".into()); st.pending_toggle_enabled = false; }
        if st.pending_toggle_opp { events.push("toggleOpponent".into()); st.pending_toggle_opp = false; }
        if st.pending_toggle_arrows { events.push("toggleArrows".into()); st.pending_toggle_arrows = false; }
        if st.pending_toggle_shot { events.push("toggleHideShot".into()); st.pending_toggle_shot = false; }
        if st.pending_toggle_rec { events.push("toggleHideRec".into()); st.pending_toggle_rec = false; }
        if st.pending_toggle_vis { events.push("toggleVisible".into()); st.pending_toggle_vis = false; }
        if st.pending_toggle_mc { events.push("toggleMoveClass".into()); st.pending_toggle_mc = false; }
        if st.pending_reset_stats { events.push("resetStats".into()); st.pending_reset_stats = false; }
        if !st.pending_tab.is_empty() {
            events.push(format!("tab:{}", st.pending_tab));
            st.pending_tab.clear();
        }
        arrows_hwnd = st.arrows_hwnd;
    }

    if parsed_ok {
        unsafe {
            let now = GetTickCount64();
            LAST_POST.store(now, Ordering::Relaxed);
            LAST_EXT_POST.store(now, Ordering::Relaxed);
        }
        if !arrows_hwnd.is_null() {
            unsafe { PostMessageW(arrows_hwnd, WM_APP + 1, 0, 0); }
        }
    }

    if events.is_empty() {
        None
    } else {
        let quoted: Vec<String> = events.into_iter().map(|e| format!("\"{e}\"")).collect();
        Some(format!("{{\"ok\":true,\"events\":[{}]}}", quoted.join(",")))
    }
}

fn classify_standalone(loss: f64, gap: f64, is_top: bool, is_sac: bool, is_mate: bool, best_win: f64) -> (&'static str, &'static str, u32) {
    if is_sac && (is_top || loss <= 1.0) && best_win < 80.0 && gap >= 12.0 {
        ("brilliant", "!!", 0x1BACA6)
    } else if is_top && ((gap >= 15.0 && best_win < 88.0) || is_mate) {
        ("great", "!", 0x5C8BB0)
    } else if is_top || loss <= 0.5 {
        ("best", "\u{2605}", 0x81B64C)
    } else if loss <= 2.0 {
        ("excellent", "\u{2713}", 0x96BC4B)
    } else if loss <= 5.0 {
        ("good", "\u{2713}", 0x96AF8B)
    } else if loss <= 10.0 {
        ("inaccuracy", "?!", 0xF7C631)
    } else if loss <= 20.0 {
        ("mistake", "?", 0xE6912C)
    } else {
        ("blunder", "??", 0xCA3431)
    }
}

fn standalone_loop() {
    let mut prev_board: Option<engine::Board> = None;
    let mut prev_lines: Vec<engine::EngineLine> = Vec::new();
    let mut prev_class_lines: Vec<engine::EngineLine> = Vec::new();
    let mut win_losses: Vec<f64> = Vec::new();
    let mut last_notify_until: u64 = 0;
    let mut first_board = true;

    loop {
        std::thread::sleep(std::time::Duration::from_millis(320));
        let now = unsafe { GetTickCount64() };
        let last_ext = LAST_EXT_POST.load(Ordering::Relaxed);
        if last_ext != 0 && now.saturating_sub(last_ext) < 5000 {
            continue;
        }

        let (browser_fg, enabled, show_opp, show_arrows, move_class_en, best_only, search_depth, human_elo, book_cat, book_idx, scale, arrows_hwnd, reset_req) = {
            let mut st = app().lock().unwrap();
            let rr = st.pending_reset_stats;
            if rr { st.pending_reset_stats = false; }
            (
                st.browser_fg,
                st.state.enabled,
                st.state.show_opponent_arrows,
                st.state.show_arrows,
                st.state.move_class_enabled,
                st.state.best_only,
                st.state.search_depth,
                st.state.human_elo,
                st.state.book_cat,
                st.state.book_idx,
                st.scale,
                st.arrows_hwnd,
                rr,
            )
        };
        if reset_req {
            win_losses.clear();
        }
        if !browser_fg {
            continue;
        }

        let last_dom = LAST_DOM_POST.load(Ordering::Relaxed);
        let dom_active = last_dom != 0 && now.saturating_sub(last_dom) < 5000;
        if !dom_active {
            continue;
        }
        let (rect, board, my_color, played_mv, changed) = {
            let guard = ext_dom().lock().unwrap();
            let Some(ref d) = *guard else { continue; };
            if d.coach_blocked {
                drop(guard);
                let mut st = app().lock().unwrap();
                st.state.coach_blocked = true;
                st.state.arrows.clear();
                st.state.rows.clear();
                st.state.status_text = "Disabled in Play with Coach".into();
                st.state.revision = st.state.revision.wrapping_add(1);
                continue;
            }
            let ch = prev_board.as_ref().map(|p| p.sq != d.board.sq || p.turn != d.board.turn).unwrap_or(true);
            let mut pmv = if ch { d.last_move } else { None };
            if ch && pmv.is_none() {
                if let Some(ref pb) = prev_board {
                    for mv in pb.legal_moves() {
                        if pb.make_move(mv).sq == d.board.sq {
                            pmv = Some(mv);
                            break;
                        }
                    }
                }
            }
            (d.rect, d.board.clone(), d.my_color, pmv, ch)
        };

        LAST_POST.store(now, Ordering::Relaxed);
        let my_turn = board.turn == my_color;
        let flipped = my_color == engine::Color::Black;

        let mut note_update: Option<String> = None;
        let mut badge_update: Option<model::MoveBadge> = None;
        let mut opp_notify_update: Option<String> = None;

        if changed {
            if let (Some(mv), Some(ref pb)) = (played_mv, &prev_board) {
                let mv_text = engine::describe_move(pb, mv);
                let who = if pb.turn == engine::Color::White { "White" } else { "Black" };
                if pb.turn != my_color {
                    opp_notify_update = Some(format!("Opponent played {mv_text} \u{2014} Your turn"));
                    last_notify_until = now + 4500;
                } else {
                    opp_notify_update = Some(String::new());
                    last_notify_until = 0;
                }

                if move_class_en && !prev_class_lines.is_empty() {
                    let best = &prev_class_lines[0];
                    let gap = prev_class_lines.get(1).map(|s| (best.win - s.win).max(0.0)).unwrap_or(0.0);
                    let played = prev_class_lines.iter().find(|l| l.mv == mv);
                    let is_top = played.map(|p| p.rank == 1).unwrap_or(false);
                    let loss = if let Some(p) = played {
                        (best.win - p.win).max(0.0)
                    } else {
                        let opp_lines = engine::search_multipv(&board, 5, 220, 1);
                        let after_win = opp_lines.first().map(|l| 100.0 - l.win).unwrap_or(best.win);
                        (best.win - after_win).max(0.0)
                    };
                    let val = |k: engine::PieceType| match k {
                        engine::PieceType::Pawn => 1,
                        engine::PieceType::Knight | engine::PieceType::Bishop => 3,
                        engine::PieceType::Rook => 5,
                        engine::PieceType::Queen => 9,
                        engine::PieceType::King => 0,
                    };
                    let m_val = pb.sq[mv.from as usize].map(|p| val(p.kind)).unwrap_or(0);
                    let c_val = pb.sq[mv.to as usize].map(|p| val(p.kind)).unwrap_or(0);
                    let is_sac = board.is_attacked(mv.to, board.turn) && m_val >= 3 && m_val > c_val;
                    let (key, sym, col) = classify_standalone(loss, gap, is_top, is_sac, best.mate.is_some(), best.win);
                    win_losses.push(loss);
                    let (cx, cy) = sq_to_screen_center(mv.to, &rect, flipped);
                    badge_update = Some(model::MoveBadge {
                        active: true,
                        x: (cx + rect.cell as f64 * 0.34) / scale,
                        y: (cy - rect.cell as f64 * 0.34) / scale,
                        radius: (rect.cell as f64 * 0.17).max(8.0) / scale,
                        color: col,
                        key: key.to_string(),
                        symbol: sym.to_string(),
                    });
                    note_update = Some(format!(
                        "{who} played {mv_text} \u{2014} {key}{}",
                        if is_top { String::new() } else { format!(" (\u{2212}{}%)", loss.round() as i32) }
                    ));
                }
            } else {
                note_update = Some(String::new());
                badge_update = Some(model::MoveBadge::default());
            }
        } else if last_notify_until != 0 && now > last_notify_until {
            opp_notify_update = Some(String::new());
            last_notify_until = 0;
        }

        let active_turn = enabled && (my_turn || show_opp);
        let need_search = changed && (active_turn || move_class_en);
        let mut lines = if need_search {
            let eff_depth = match human_elo {
                100 => 2,
                300 => 3,
                500 => 4,
                800 | 1000 => 5,
                _ => search_depth,
            };
            let eff_ms = match human_elo {
                100 | 300 => 140,
                500 | 800 => 240,
                _ => 520,
            };
            let found = engine::search_multipv(&board, eff_depth, eff_ms, 3);
            if active_turn && human_elo > 0 && !found.is_empty() {
                // Position-adaptive human pacing:
                // - Obvious recapture / forced move (gap >= 18% or <= 2 legal moves): fast (80-220ms)
                // - Normal position: medium (260-600ms)
                // - Complex/equal tactical position (top 3 within 3%): longer (700-1300ms)
                let gap = found.get(1).map(|s| (found[0].win - s.win).abs()).unwrap_or(50.0);
                let spread = found.get(2).map(|s| (found[0].win - s.win).abs()).unwrap_or(10.0);
                let delay_ms = if gap >= 18.0 || board.legal_moves().len() <= 3 {
                    80 + (now % 140)
                } else if spread < 3.0 {
                    700 + (now % 600)
                } else {
                    260 + (now % 340)
                };
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            }
            prev_class_lines = if move_class_en {
                if eff_depth >= 6 {
                    found.clone()
                } else {
                    engine::search_multipv(&board, 6, 280, 3)
                }
            } else {
                Vec::new()
            };
            prev_lines = found.clone();
            prev_board = Some(board.clone());
            found
        } else if changed {
            prev_board = Some(board.clone());
            prev_lines.clear();
            prev_class_lines.clear();
            Vec::new()
        } else {
            prev_lines.clone()
        };
        if active_turn && human_elo > 0 && lines.len() >= 2 {
            let tol = match human_elo {
                100 => 45.0,
                300 => 32.0,
                500 => 22.0,
                800 => 16.0,
                1000 => 13.0,
                1200 => 10.0,
                1600 => 5.5,
                _ => 2.5,
            };
            let best_win = lines[0].win;
            let mut pos_hash: u64 = 0xcbf29ce484222325;
            for (idx, cell) in board.sq.iter().enumerate() {
                let v = match cell {
                    None => 0u64,
                    Some(p) => (idx as u64) * 31 + (p.kind as u64 + 1) + if p.color == engine::Color::Black { 16 } else { 0 },
                };
                pos_hash ^= v;
                pos_hash = pos_hash.wrapping_mul(0x100000001b3);
            }
            let pick = (pos_hash as usize) % lines.len();
            if pick > 0 && (best_win - lines[pick].win) <= tol {
                lines.swap(0, pick);
                for (i, l) in lines.iter_mut().enumerate() {
                    l.rank = (i + 1) as i32;
                }
            }
        }
        if active_turn && !lines.is_empty() {
            if let Some(book_mv) = book::lookup(&board, book_cat, book_idx) {
                if let Some(pos) = lines.iter().position(|l| l.mv == book_mv) {
                    let mut chosen = lines.remove(pos);
                    chosen.rank = 1;
                    lines.insert(0, chosen);
                } else {
                    lines.insert(0, engine::EngineLine {
                        rank: 1,
                        mv: book_mv,
                        cp: Some(30),
                        mate: None,
                        win: 53.0,
                        pv: vec![book_mv],
                    });
                    lines.truncate(3);
                }
                for (i, l) in lines.iter_mut().enumerate() {
                    l.rank = (i + 1) as i32;
                }
            }
        }

        // Material & phase
        let mut w_mat = 0i32;
        let mut b_mat = 0i32;
        let mut non_pawn = 0i32;
        let mut count = 0i32;
        for p in board.sq.iter().flatten() {
            count += 1;
            let v = match p.kind {
                engine::PieceType::Pawn => 1,
                engine::PieceType::Knight | engine::PieceType::Bishop => 3,
                engine::PieceType::Rook => 5,
                engine::PieceType::Queen => 9,
                engine::PieceType::King => 0,
            };
            if p.color == engine::Color::White { w_mat += v; } else { b_mat += v; }
            if p.kind != engine::PieceType::Pawn && p.kind != engine::PieceType::King { non_pawn += 1; }
        }
        let mat_diff = w_mat - b_mat;
        let mat_label = if mat_diff == 0 {
            "Even".to_string()
        } else if mat_diff > 0 {
            format!("White +{mat_diff}")
        } else {
            format!("Black +{}", -mat_diff)
        };
        let phase_label = if count >= 26 && non_pawn >= 10 {
            "Opening"
        } else if non_pawn <= 4 {
            "Endgame"
        } else {
            "Middlegame"
        };

        let arrow_colors = if my_turn { [0x81B64Cu32, 0x5B9BD5, 0x989795] } else { [0xE0524Fu32, 0xE69F45, 0x989795] };
        let look = [
            (0.115f64, 0.88f64, 0.14f64, 0.26f64),
            (0.075, 0.58, 0.12, 0.24),
            (0.060, 0.40, 0.10, 0.22),
        ];

        let max_show = if best_only { 1 } else { 3 };
        let mut arrows = Vec::new();
        if active_turn && show_arrows {
            for (i, line) in lines.iter().take(max_show).enumerate() {
                let (fx, fy) = sq_to_screen_center(line.mv.from, &rect, flipped);
                let (tx, ty) = sq_to_screen_center(line.mv.to, &rect, flipped);
                let dx = tx - fx;
                let dy = ty - fy;
                let len = (dx * dx + dy * dy).sqrt();
                if len < 1.0 { continue; }
                let (w_mul, op, tail, head) = look[i];
                let cell = rect.cell as f64;
                arrows.push(model::Arrow {
                    x1: (fx + (dx / len) * cell * tail) / scale,
                    y1: (fy + (dy / len) * cell * tail) / scale,
                    x2: (tx - (dx / len) * cell * head) / scale,
                    y2: (ty - (dy / len) * cell * head) / scale,
                    color: arrow_colors[i],
                    width: (cell * w_mul) / scale,
                    opacity: op,
                });
            }
        }

        let rows: Vec<model::PanelRow> = if active_turn {
            lines.iter().take(max_show).map(|l| {
                let cont = l.pv.iter().skip(1).take(3)
                    .map(|&m| engine::sq_name(m.from) + "\u{2192}" + &engine::sq_name(m.to))
                    .collect::<Vec<_>>()
                    .join(" ");
                model::PanelRow {
                    rank: l.rank,
                    mv: engine::describe_move(&board, l.mv),
                    eval: engine::format_eval(l.cp, l.mate),
                    percent: format!("{}%", l.win.round() as i32),
                    continuation: cont,
                    best: l.rank == 1,
                }
            }).collect()
        } else {
            Vec::new()
        };

        let acc = if win_losses.is_empty() {
            100
        } else {
            let avg = win_losses.iter().sum::<f64>() / (win_losses.len() as f64);
            (100.0 - avg * 1.4).round().clamp(0.0, 100.0) as i32
        };

        let eval_white_pct = if let Some(top) = lines.first() {
            if let Some(m) = top.mate {
                let wm = if board.turn == engine::Color::White { m > 0 } else { m < 0 };
                if wm { 96.0 } else { 4.0 }
            } else {
                let wcp = if board.turn == engine::Color::White { top.cp.unwrap_or(0) } else { -top.cp.unwrap_or(0) };
                engine::win_from_cp(wcp).clamp(4.0, 96.0)
            }
        } else {
            50.0
        };

        {
            let mut st = app().lock().unwrap();
            if first_board {
                st.state.visible = true;
                st.state.fab_visible = true;
                first_board = false;
            }
            st.state.dpr = scale;
            st.state.my_turn = my_turn;
            st.state.panel_x = (rect.x + rect.cell * 8) as f64 / scale + 12.0;
            st.state.panel_y = rect.y as f64 / scale;
            st.state.fab_x = 20.0;
            st.state.fab_y = 120.0;
            st.state.my_color_label = if my_color == engine::Color::White { "White".into() } else { "Black".into() };
            st.state.phase_label = phase_label.into();
            st.state.material_label = mat_label;
            st.state.current_fen = board.to_fen();
            st.state.accuracy = acc;
            st.state.eval_white_pct = eval_white_pct;
            st.state.head_eval = rows.first().map(|r| r.eval.clone()).unwrap_or_default();
            st.state.subtitle = if my_turn { "BEST MOVES".into() } else { "OPPONENT MOVES".into() };
            st.state.status_text = if !enabled {
                "Cheats disabled \u{2014} enable in Home tab".into()
            } else if !my_turn && !show_opp {
                format!("Playing {} \u{00B7} Waiting for your move\u{2026}", st.state.my_color_label)
            } else {
                String::new()
            };
            st.state.rows = rows;
            st.state.arrows = arrows;
            if let Some(n) = note_update { st.state.note = n; }
            if let Some(b) = badge_update { st.state.move_badge = b; }
            if let Some(on) = opp_notify_update { st.state.opp_notify = on; }
            st.state.revision = st.state.revision.wrapping_add(1);
        }

        if !arrows_hwnd.is_null() {
            unsafe { PostMessageW(arrows_hwnd, WM_APP + 1, 0, 0); }
        }
    }
}

fn native_host_loop() {
    use std::io::{Read, Write};
    let mut stdin = std::io::stdin().lock();
    let mut len_buf = [0u8; 4];
    loop {
        if stdin.read_exact(&mut len_buf).is_err() {
            break;
        }
        let len = u32::from_le_bytes(len_buf) as usize;
        if len == 0 || len > 1024 * 1024 {
            break;
        }
        let mut msg = vec![0u8; len];
        if stdin.read_exact(&mut msg).is_err() {
            break;
        }
        if let Ok(mut sock) = std::net::TcpStream::connect(("127.0.0.1", PORT)) {
            let _ = sock.set_write_timeout(Some(std::time::Duration::from_millis(800)));
            let req = format!(
                "POST /{TOKEN}/dom HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                msg.len()
            );
            let _ = sock.write_all(req.as_bytes());
            let _ = sock.write_all(&msg);
        }
    }
}

fn register_native_host() {
    let Ok(exe) = std::env::current_exe() else { return; };
    let Ok(local) = std::env::var("LOCALAPPDATA") else { return; };
    let dir = std::path::PathBuf::from(local).join("UnChess");
    let _ = std::fs::create_dir_all(&dir);
    let manifest_path = dir.join("com.unchess.host.json");
    let exe_esc = exe.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
    let json = format!(
        "{{\n  \"name\": \"com.unchess.host\",\n  \"description\": \"UnChess Native Bridge\",\n  \"path\": \"{exe_esc}\",\n  \"type\": \"stdio\",\n  \"allowed_origins\": [\"chrome-extension://acjimjgicjhodpccndppppppbhonhloj/\"]\n}}\n"
    );
    let _ = std::fs::write(&manifest_path, json);
    let mstr = manifest_path.to_string_lossy().to_string();
    let mw = wide(&mstr);
    const HKEY_CURRENT_USER: *mut c_void = 0x80000001u32 as usize as *mut c_void;
    const KEY_WRITE: u32 = 0x20006;
    const REG_SZ: u32 = 1;
    for sub in [
        "Software\\Chromium\\NativeMessagingHosts\\com.unchess.host",
        "Software\\Google\\Chrome\\NativeMessagingHosts\\com.unchess.host",
        "Software\\BraveSoftware\\Brave-Browser\\NativeMessagingHosts\\com.unchess.host",
        "Software\\Microsoft\\Edge\\NativeMessagingHosts\\com.unchess.host",
    ] {
        let sub_w = wide(sub);
        let mut hkey: *mut c_void = null_mut();
        unsafe {
            if RegCreateKeyExW(HKEY_CURRENT_USER, sub_w.as_ptr(), 0, null_mut(), 0, KEY_WRITE, null_mut(), &mut hkey, null_mut()) == 0 {
                let _ = RegSetValueExW(hkey, null_mut(), 0, REG_SZ, mw.as_ptr() as *const u8, (mw.len() * 2) as u32);
                RegCloseKey(hkey);
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--native-host" || a.starts_with("chrome-extension://")) {
        native_host_loop();
        return;
    }
    register_native_host();

    unsafe {
        let mtx_name = wide("UnChessOverlaySingleInstance");
        let mtx = CreateMutexW(null_mut(), 1, mtx_name.as_ptr());
        if !mtx.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let msg = wide("UnChess overlay is already running.");
            let cap = wide("UnChess");
            MessageBoxW(null_mut(), msg.as_ptr(), cap.as_ptr(), 0x40);
            return;
        }

        let quiet = args.iter().any(|a| a == "--quiet");
        CAPTURE_VISIBLE.store(args.iter().any(|a| a == "--capture-visible"), Ordering::Relaxed);

        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let mut gp_token: usize = 0;
        let gp_input = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: null_mut(),
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        if GdiplusStartup(&mut gp_token, &gp_input, null_mut()) != 0 {
            return;
        }

        let screen = GetDC(null_mut());
        let dpi = GetDeviceCaps(screen, LOGPIXELSX);
        ReleaseDC(null_mut(), screen);
        let scale = if dpi > 0 { dpi as f64 / 96.0 } else { 1.0 };

        let inst = GetModuleHandleW(null_mut());
        let c_arrows = wide("UnChessArrowsWindow");
        let c_panel = wide("UnChessPanelWindow");
        let c_fab = wide("UnChessFabWindow");
        let title = wide("UnChess");

        let wc_arrows = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(arrows_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: inst,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: c_arrows.as_ptr(),
            hIconSm: null_mut(),
        };
        let wc_panel = WNDCLASSEXW {
            lpfnWndProc: Some(panel_proc),
            lpszClassName: c_panel.as_ptr(),
            ..wc_arrows
        };
        let wc_fab = WNDCLASSEXW {
            lpfnWndProc: Some(fab_proc),
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            lpszClassName: c_fab.as_ptr(),
            ..wc_arrows
        };

        if RegisterClassExW(&wc_arrows) == 0 || RegisterClassExW(&wc_panel) == 0 || RegisterClassExW(&wc_fab) == 0 {
            return;
        }

        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);

        let arrows = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            c_arrows.as_ptr(), title.as_ptr(), WS_POPUP, vx, vy, vw, vh, null_mut(), null_mut(), inst, null_mut(),
        );
        let panel = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            c_panel.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 100, 100, null_mut(), null_mut(), inst, null_mut(),
        );
        let fab = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            c_fab.as_ptr(), title.as_ptr(), WS_POPUP, 20, 120, 38, 38, null_mut(), null_mut(), inst, null_mut(),
        );
        if arrows.is_null() || panel.is_null() || fab.is_null() {
            return;
        }

        disable_shadow(arrows);
        disable_shadow(panel);
        disable_shadow(fab);

        {
            let mut st = app().lock().unwrap();
            st.arrows_hwnd = arrows;
            st.panel_hwnd = panel;
            st.fab_hwnd = fab;
            st.scale = scale;
            st.state.dpr = scale;
            st.state.visible = true;
            st.state.fab_visible = true;
            st.state.panel_x = 80.0;
            st.state.panel_y = 80.0;
            st.state.status_text = "Waiting for Chess.com board\u{2026}".into();
            update_affinity_locked(&mut st);
        }

        ShowWindow(arrows, SW_HIDE);
        ShowWindow(panel, SW_HIDE);
        ShowWindow(fab, SW_HIDE);
        SetTimer(arrows, 1, 100, null_mut());
        LAST_POST.store(GetTickCount64(), Ordering::Relaxed);

        std::panic::set_hook(Box::new(|info| {
            let p = std::env::temp_dir().join("unchess_crash.log");
            let _ = std::fs::write(p, format!("{info}\n"));
        }));

        let _ = std::thread::Builder::new()
            .name("http".into())
            .spawn(move || {
                let _ = http::serve(PORT, TOKEN, handle_http_post);
            });

        let _ = std::thread::Builder::new()
            .name("engine".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(|| {
                loop {
                    let res = std::panic::catch_unwind(standalone_loop);
                    if res.is_ok() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
            });

        let mut msg = std::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.hwnd == arrows && msg.message == WM_APP + 1 {
                render_all(false);
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        UI_SURFACES.with(|cell| {
            let mut surfs = cell.borrow_mut();
            surfs.0.release();
            surfs.1.release();
            surfs.2.release();
        });
        GdiplusShutdown(gp_token);
        if !mtx.is_null() {
            CloseHandle(mtx);
        }
    }
}
