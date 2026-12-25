use std::ffi::c_void;
use std::ptr::null_mut;

use crate::mods::{ModFilter, ModItem};
use crate::openings::{self, Category};
use crate::updater::CURRENT_VERSION;
use crate::win::*;

pub const PANEL_W: f32 = 304.0;
pub const HEAD_H: f32 = 42.0;
pub const TABS_H: f32 = 36.0;
pub const CTRL_H: f32 = 58.0;
pub const FAB_SZ: f32 = 42.0;

// 100% solid opaque Chess.com dark palette (zero transparency, zero cyan)
const C_BG: u32 = 0xFF24231F;
const C_HEAD: u32 = 0xFF1C1B18;
const C_CARD: u32 = 0xFF2E2D28;
const C_BORDER: u32 = 0xFF3E3C36;
const C_DIV: u32 = 0xFF33312C;
const C_BTN: u32 = 0xFF35332E;
const C_BTN_HOV: u32 = 0xFF424039;
const C_TRACK: u32 = 0xFF3B3933;

const C_GREEN: u32 = 0xFF81B64C;
const C_GREEN_HI: u32 = 0xFFA3D160;
const C_GREEN_SH: u32 = 0xFF4E7837;
const C_SLATE: u32 = 0xFF989795;
const C_RED: u32 = 0xFFE0524F;
const C_ORANGE: u32 = 0xFFE69F45;
const C_BLUE: u32 = 0xFF5C8BB0;
const C_YELLOW: u32 = 0xFFF7C631;
const C_BOOK: u32 = 0xFFA88865;
const C_TEAL: u32 = 0xFF1BACA6; // Brilliant move badge only

const C_TEXT_W: u32 = 0xFFFFFFFF;
const C_TEXT_P: u32 = 0xFFEEEED2;
const C_TEXT_S: u32 = 0xFFCECCC8;
const C_TEXT_M: u32 = 0xFF92908C;

const C_ON_G_BG: u32 = 0xFF2F3E24;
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
    pub depth: i32,
    pub human_elo: i32,
    pub book_cat: Category,
    pub book_idx: usize,
    pub picker_open: bool,
    pub active_tab: u8, // 0=Home, 1=Chess, 2=Cheats, 3=Mods, 4=Settings
    pub mod_filter: ModFilter,
    pub mod_cfg_idx: Option<usize>, // Some(idx) opens Minecraft Mod Menu-style config screen
    pub mods: Vec<ModItem>,
    pub theme_idx: usize,
    pub custom_theme_path: String,
    pub text_pct: i32,
    pub ui_pct: i32,
    pub supported_tabs_only: bool,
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
    pub update_channel: crate::updater::UpdateChannel,
    pub discord_rpc: bool,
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
            show_pv: false, // PV disabled by default
            show_eval: true,
            depth: 7,
            human_elo: 1600,
            book_cat: Category::Auto,
            book_idx: 0,
            picker_open: false,
            active_tab: 2,
            mod_filter: ModFilter::All,
            mod_cfg_idx: None,
            mods: crate::mods::default_mods(),
            theme_idx: 0,
            custom_theme_path: String::new(),
            text_pct: 100,
            ui_pct: 100,
            supported_tabs_only: true,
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
            update_status: format!("v{CURRENT_VERSION} \u{00B7} nightly"),
            update_busy: false,
            update_channel: crate::updater::UpdateChannel::Nightly,
            discord_rpc: true,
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
    TabSettings,
    HeroToggle,
    DiscordRpcToggle,
    CheckUpdate,
    UpdateChannelToggle,
    Website,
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
    // Mod Config screen controls
    CfgBack,
    CfgPrimary,
    CfgSliderMinus,
    CfgSliderPlus,
    CfgBool1,
    CfgBool2,
    CfgReset,
    CfgDone,
    // Settings tab controls
    SetThemeCycle,
    SetTheme(usize),
    SetThemeCustom,
    SetTextMinus,
    SetTextPlus,
    SetUiMinus,
    SetUiPlus,
    SetTabsOnly,
    SetReset,
}

pub struct HitBoxes {
    pub kill: RectF,
    pub close: RectF,
    pub tabs: [RectF; 5],
    pub hero: RectF,
    pub discord_rpc: RectF,
    pub check_update: RectF,
    pub update_channel: RectF,
    pub website: RectF,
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
    pub mod_rows: Vec<(usize, RectF, RectF, RectF)>,
    pub cfg_back: RectF,
    pub cfg_primary: RectF,
    pub cfg_minus: RectF,
    pub cfg_plus: RectF,
    pub cfg_b1: RectF,
    pub cfg_b2: RectF,
    pub cfg_reset: RectF,
    pub cfg_done: RectF,
    pub set_theme: RectF,
    pub set_themes: [RectF; 6],
    pub set_custom: RectF,
    pub set_text_m: RectF,
    pub set_text_p: RectF,
    pub set_ui_m: RectF,
    pub set_ui_p: RectF,
    pub set_tabs_only: RectF,
    pub set_reset: RectF,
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
        return h + 216.0;
    }
    if s.active_tab == 1 {
        return h + 150.0;
    }
    if s.active_tab == 3 {
        if s.mod_cfg_idx.is_some() {
            return h + 236.0;
        }
        let count = filtered_mod_indices(s).len().min(6);
        let body_h = if count == 0 { 44.0 } else { count as f32 * 48.0 };
        return h + 36.0 + body_h + 42.0;
    }
    if s.active_tab == 4 {
        return h + 264.0;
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
    h += 66.0;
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
    let tw = fw / 5.0;
    let tabs = [
        RectF { x: 0.0, y: head_h, width: tw, height: tabs_h },
        RectF { x: tw, y: head_h, width: tw, height: tabs_h },
        RectF { x: tw * 2.0, y: head_h, width: tw, height: tabs_h },
        RectF { x: tw * 3.0, y: head_h, width: tw, height: tabs_h },
        RectF { x: tw * 4.0, y: head_h, width: tw, height: tabs_h },
    ];
    let body_top = head_h + tabs_h;
    let hero = RectF { x: pad, y: body_top + 11.0 * sc, width: fw - pad * 2.0, height: 34.0 * sc };
    let discord_rpc = RectF { x: pad, y: body_top + 109.0 * sc, width: fw - pad * 2.0, height: 24.0 * sc };
    let ch_sz = 28.0 * sc;
    let check_update = RectF { x: pad, y: body_top + 140.0 * sc, width: fw - pad * 2.0 - ch_sz * 2.0 - 10.0 * sc, height: ch_sz };
    let update_channel = RectF { x: check_update.x + check_update.width + 5.0 * sc, y: body_top + 140.0 * sc, width: ch_sz, height: ch_sz };
    let website = RectF { x: update_channel.x + ch_sz + 5.0 * sc, y: body_top + 140.0 * sc, width: ch_sz, height: ch_sz };

    let move_class = RectF { x: pad, y: body_top + 12.0 * sc, width: fw - pad * 2.0, height: 28.0 * sc };
    let reset_stats = RectF { x: pad, y: body_top + 114.0 * sc, width: fw - pad * 2.0, height: 24.0 * sc };

    let gap_x = 6.0 * sc;
    let btn_w = (fw - pad * 2.0 - gap_x) / 2.0;
    let btn_h = 22.0 * sc;
    let top_y = body_top + 6.0 * sc;
    let bot_y = top_y + btn_h + 5.0 * sc;

    let foot_h = (if !s.note.is_empty() { 86.0 } else { 64.0 }) * sc;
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
        let del_r = RectF { x: fw - pad - 24.0 * sc, y: my + 10.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
        let cfg_r = RectF { x: del_r.x - 23.0 * sc, y: my + 10.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
        let tog_r = RectF { x: cfg_r.x - 34.0 * sc, y: my + 11.0 * sc, width: 30.0 * sc, height: 18.0 * sc };
        mod_rows.push((idx, tog_r, cfg_r, del_r));
        my += 48.0 * sc;
    }
    let add_sz = 28.0 * sc;
    let mod_add = RectF { x: (fw - add_sz) / 2.0, y: fh - add_sz - 10.0 * sc, width: add_sz, height: add_sz };

    // Mod Config screen (Mod Menu / Cloth Config style)
    let cfg_back = RectF { x: pad, y: body_top + 8.0 * sc, width: 26.0 * sc, height: 22.0 * sc };
    let cfg_primary = RectF { x: fw - pad - 96.0 * sc, y: body_top + 44.0 * sc, width: 88.0 * sc, height: 22.0 * sc };
    let cfg_plus = RectF { x: fw - pad - 28.0 * sc, y: body_top + 82.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
    let cfg_minus = RectF { x: fw - pad - 110.0 * sc, y: body_top + 82.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
    let cfg_b1 = RectF { x: fw - pad - 42.0 * sc, y: body_top + 122.0 * sc, width: 34.0 * sc, height: 18.0 * sc };
    let cfg_b2 = RectF { x: fw - pad - 42.0 * sc, y: body_top + 158.0 * sc, width: 34.0 * sc, height: 18.0 * sc };
    let cfw = (fw - pad * 2.0 - 6.0 * sc) / 2.0;
    let cfg_reset = RectF { x: pad, y: fh - 34.0 * sc, width: cfw, height: 25.0 * sc };
    let cfg_done = RectF { x: pad + cfw + 6.0 * sc, y: fh - 34.0 * sc, width: cfw, height: 25.0 * sc };

    let set_theme = RectF { x: 0.0, y: 0.0, width: 0.0, height: 0.0 };
    let set_custom = RectF { x: fw - pad - 24.0 * sc, y: body_top + 7.0 * sc, width: 22.0 * sc, height: 20.0 * sc };
    let mut set_themes = [RectF { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }; 6];
    let sw_gap = 4.0 * sc;
    let sw_w = (fw - pad * 2.0 - sw_gap * 2.0) / 3.0;
    for i in 0..6 {
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        set_themes[i] = RectF {
            x: pad + col * (sw_w + sw_gap),
            y: body_top + 31.0 * sc + row * 26.0 * sc,
            width: sw_w,
            height: 22.0 * sc,
        };
    }
    let set_text_p = RectF { x: fw - pad - 28.0 * sc, y: body_top + 96.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
    let set_text_m = RectF { x: set_text_p.x - 62.0 * sc, y: body_top + 96.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
    let set_ui_p = RectF { x: fw - pad - 28.0 * sc, y: body_top + 132.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
    let set_ui_m = RectF { x: set_ui_p.x - 62.0 * sc, y: body_top + 132.0 * sc, width: 20.0 * sc, height: 20.0 * sc };
    let set_tabs_only = RectF { x: fw - pad - 42.0 * sc, y: body_top + 170.0 * sc, width: 34.0 * sc, height: 18.0 * sc };
    let set_reset = RectF { x: pad, y: fh - 34.0 * sc, width: fw - pad * 2.0, height: 24.0 * sc };

    HitBoxes {
        kill, close, tabs, hero, discord_rpc, check_update, update_channel, website, move_class, reset_stats,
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
        cfg_back, cfg_primary, cfg_minus, cfg_plus, cfg_b1, cfg_b2, cfg_reset, cfg_done,
        set_theme, set_themes, set_custom, set_text_m, set_text_p, set_ui_m, set_ui_p, set_tabs_only, set_reset,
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
    GdipSetSmoothingMode(g, 4);
    GdipSetTextRenderingHint(g, 5);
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

/* ---------- Custom Vector Logo & Clean Icons ---------- */

unsafe fn draw_unchess_logo(g: *mut c_void, x: f32, y: f32, sz: f32, _active: bool) {
    // Improved flat minimalistic Chess.com 2x2 chessboard + tapered outlined green rook
    let cream: u32 = 0xFFEEEED2;
    let board_g: u32 = 0xFF769656;
    let outline: u32 = 0xFF456B2E;
    let r = sz * 0.20;
    let half = sz * 0.5;

    fill_rr(g, cream, x, y, sz, sz, r);
    GdipSetClipRect(g, x + half, y, half + 1.0, half, 0);
    fill_rr(g, board_g, x, y, sz, sz, r);
    GdipResetClip(g);
    GdipSetClipRect(g, x, y + half, half, half + 1.0, 0);
    fill_rr(g, board_g, x, y, sz, sz, r);
    GdipResetClip(g);
    stroke_rr(g, outline, (sz * 0.048).max(1.0), x + 0.5, y + 0.5, sz - 1.0, sz - 1.0, r);

    let pts: [(f32, f32); 20] = [
        (72.0, 48.0), (96.0, 48.0), (96.0, 76.0), (116.0, 76.0), (116.0, 48.0),
        (140.0, 48.0), (140.0, 76.0), (160.0, 76.0), (160.0, 48.0), (184.0, 48.0),
        (184.0, 94.0), (166.0, 112.0), (160.0, 168.0), (184.0, 186.0), (184.0, 206.0),
        (72.0, 206.0), (72.0, 186.0), (96.0, 168.0), (90.0, 112.0), (72.0, 94.0),
    ];
    let k = sz / 256.0;
    let mut p = null_mut();
    GdipCreatePath(0, &mut p);
    GdipStartPathFigure(p);
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        GdipAddPathLine(p, x + a.0 * k, y + a.1 * k, x + b.0 * k, y + b.1 * k);
    }
    GdipClosePathFigure(p);
    let mut br = null_mut();
    GdipCreateSolidFill(cream, &mut br);
    GdipFillPath(g, br, p);
    GdipDeleteBrush(br);
    let mut pen = null_mut();
    GdipCreatePen1(outline, (12.0 * k).max(1.15), 2, &mut pen);
    GdipSetPenLineJoin(pen, 2);
    GdipDrawPath(g, pen, p);
    GdipDeletePath(p);
    GdipDrawLine(g, pen, x + 90.0 * k, y + 112.0 * k, x + 166.0 * k, y + 112.0 * k);
    GdipDrawLine(g, pen, x + 96.0 * k, y + 168.0 * k, x + 160.0 * k, y + 168.0 * k);
    GdipDeletePen(pen);
}

unsafe fn draw_icon_channel(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32, nightly: bool) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipSetPenStartCap(pen, 2);
    GdipSetPenEndCap(pen, 2);
    if nightly {
        // Git-branch style icon for nightly channel
        GdipDrawLine(g, pen, cx - r * 0.5, cy - r * 0.75, cx - r * 0.5, cy + r * 0.75);
        GdipDrawLine(g, pen, cx - r * 0.5, cy + r * 0.2, cx + r * 0.45, cy - r * 0.35);
        fill_circle(g, col, cx - r * 0.78, cy - r * 0.95, r * 0.56, r * 0.56);
        fill_circle(g, col, cx - r * 0.78, cy + r * 0.40, r * 0.56, r * 0.56);
        fill_circle(g, col, cx + r * 0.20, cy - r * 0.65, r * 0.56, r * 0.56);
    } else {
        // Tag / release badge icon for stable releases channel
        let mut p = null_mut();
        GdipCreatePath(0, &mut p);
        GdipStartPathFigure(p);
        GdipAddPathLine(p, cx - r * 0.75, cy - r * 0.15, cx - r * 0.10, cy - r * 0.80);
        GdipAddPathLine(p, cx - r * 0.10, cy - r * 0.80, cx + r * 0.75, cy - r * 0.80);
        GdipAddPathLine(p, cx + r * 0.75, cy - r * 0.80, cx + r * 0.75, cy + r * 0.05);
        GdipAddPathLine(p, cx + r * 0.75, cy + r * 0.05, cx + r * 0.10, cy + r * 0.75);
        GdipAddPathLine(p, cx + r * 0.10, cy + r * 0.75, cx - r * 0.75, cy - r * 0.15);
        GdipClosePathFigure(p);
        GdipDrawPath(g, pen, p);
        GdipDeletePath(p);
        fill_circle(g, col, cx + r * 0.22, cy - r * 0.50, r * 0.34, r * 0.34);
    }
    GdipDeletePen(pen);
}

unsafe fn draw_icon_globe(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipDrawEllipse(g, pen, cx - r, cy - r, r * 2.0, r * 2.0);
    GdipDrawEllipse(g, pen, cx - r * 0.45, cy - r, r * 0.9, r * 2.0);
    GdipDrawLine(g, pen, cx - r, cy, cx + r, cy);
    GdipDeletePen(pen);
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

unsafe fn draw_icon_back(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipSetPenStartCap(pen, 2);
    GdipSetPenEndCap(pen, 2);
    GdipDrawLine(g, pen, cx + r * 0.7, cy, cx - r * 0.7, cy);
    GdipDrawLine(g, pen, cx - r * 0.1, cy - r * 0.65, cx - r * 0.75, cy);
    GdipDrawLine(g, pen, cx - r * 0.75, cy, cx - r * 0.1, cy + r * 0.65);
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

unsafe fn draw_icon_plus(g: *mut c_void, cx: f32, cy: f32, r: f32, col: u32, lw: f32) {
    let mut pen = null_mut();
    GdipCreatePen1(col, lw, 2, &mut pen);
    GdipSetPenStartCap(pen, 2);
    GdipSetPenEndCap(pen, 2);
    GdipDrawLine(g, pen, cx - r, cy, cx + r, cy);
    GdipDrawLine(g, pen, cx, cy - r, cx, cy + r);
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
    let r = (b.radius * sc).max(9.5) as f32;
    let rgb = b.color & 0x00FFFFFF;
    // Darker 3D bottom bevel matching Chess.com brand move-classification icons
    let dr = (((rgb >> 16) & 0xFF) as f32 * 0.72) as u32;
    let dg = (((rgb >> 8) & 0xFF) as f32 * 0.72) as u32;
    let db = ((rgb & 0xFF) as f32 * 0.72) as u32;
    let bevel = 0xFF000000 | (dr << 16) | (dg << 8) | db;
    let top = 0xFF000000 | rgb;
    let bevel_off = (r * 0.14).max(1.5);
    fill_circle(g, bevel, cx - r, cy - r + bevel_off, r * 2.0, r * 2.0);
    fill_circle(g, top, cx - r, cy - r, r * 2.0, r * 2.0);
    let mut pen = null_mut();
    GdipCreatePen1(0x33FFFFFF, (1.0 * sc as f32).max(0.8), 2, &mut pen);
    GdipDrawEllipse(g, pen, cx - r + 0.5, cy - r + 0.5, r * 2.0 - 1.0, r * 2.0 - 1.0);
    GdipDeletePen(pen);
    let fsz = if b.symbol.len() > 1 { r * 0.90 } else { r * 1.15 };
    // Subtle symbol shadow + crisp white symbol
    text(g, &b.symbol, fsz, true, bevel, cx - r, cy - r + (r * 0.08).max(0.9), r * 2.0, r * 2.0, 1);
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
                for a in s.arrows.iter().rev() { draw_arrow(gp.0, a, d_scale, vx, vy); }
            }
            if s.badge.active { draw_badge(gp.0, &s.badge, d_scale, vx, vy); }
        }
        present(hwnd, surf.dc, scr, vw, vh);
    }
    ReleaseDC(null_mut(), scr);
}

pub unsafe fn render_panel(
    surf: &mut Surface, hwnd: HWND, s: &UiState, d_scale: f64, hover: Hit,
    show_ok: bool, moved: bool,
) {
    let ui_scale = d_scale * (s.ui_pct.clamp(80, 130) as f64 / 100.0);
    let tx_scale = s.text_pct.clamp(85, 125) as f32 / 100.0;
    let th_base = crate::theme::get(s.theme_idx);
    let th = if !s.custom_theme_path.is_empty() {
        crate::theme::load_custom_overrides(&s.custom_theme_path, th_base)
    } else {
        th_base
    };
    let pw = (PANEL_W as f64 * ui_scale).round() as i32;
    let ph = (panel_height_css(s) as f64 * ui_scale).round() as i32;
    let d_scale = ui_scale;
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

            // 100% solid opaque themed panel base
            fill_rr(g, th.bg, 0.5, 0.5, fw - 1.0, fh - 1.0, rad);
            GdipSetClipRect(g, 0.0, 0.0, fw, head_h + tabs_h, 0);
            fill_rr(g, th.head, 0.5, 0.5, fw - 1.0, head_h + tabs_h + rad, rad);
            GdipResetClip(g);
            GdipSetClipRect(g, 0.0, 0.0, fw, 2.5 * sc, 0);
            fill_rr(g, if s.enabled { th.accent } else { C_SLATE }, 0.5, 0.5, fw - 1.0, 10.0 * sc, rad);
            GdipResetClip(g);
            line(g, th.border, 1.0, 0.0, head_h, fw, head_h);
            line(g, th.border, 1.0, 0.0, head_h + tabs_h, fw, head_h + tabs_h);
            stroke_rr(g, th.border, 1.0, 0.5, 0.5, fw - 1.0, fh - 1.0, rad);

            // Header logo + title + turn + eval + Kill & Close icons
            draw_unchess_logo(g, pad, (head_h - 22.0 * sc) / 2.0, 22.0 * sc, s.enabled);
            text(g, "UnChess", 13.0 * sc * tx_scale, true, th.text_w, pad + 26.0 * sc, 0.0, 62.0 * sc, head_h, 0);
            let turn_lbl = if !s.enabled { "Paused" } else if s.my_turn { "Your turn" } else { "Opp turn" };
            let turn_col = if !s.enabled { th.text_m } else if s.my_turn { th.accent_hi } else { C_ORANGE };
            text(g, turn_lbl, 10.2 * sc * tx_scale, true, turn_col, pad + 88.0 * sc, 0.0, 56.0 * sc, head_h, 0);

            let b = compute_hits(s, fw, sc, fh);
            if s.enabled && !s.head_eval.is_empty() {
                let ec = if s.head_eval.starts_with('+') || s.head_eval.starts_with('M') { C_GREEN_HI }
                    else if s.head_eval.starts_with('-') { C_RED } else { C_TEXT_S };
                fill_rr(g, C_CARD, b.kill.x - 53.0 * sc, (head_h - 20.0 * sc) / 2.0, 48.0 * sc, 20.0 * sc, 4.0 * sc);
                text(g, &s.head_eval, 10.5 * sc, true, ec, b.kill.x - 53.0 * sc, (head_h - 20.0 * sc) / 2.0, 48.0 * sc, 20.0 * sc, 1);
            }
            if hover == Hit::Kill { fill_rr(g, C_ON_R_BG, b.kill.x, b.kill.y, b.kill.width, b.kill.height, 5.0 * sc); }
            draw_icon_power(g, b.kill.x + b.kill.width / 2.0, b.kill.y + b.kill.height / 2.0, 5.2 * sc, if hover == Hit::Kill { C_RED } else { C_TEXT_M }, 1.6 * sc);
            if hover == Hit::Close { fill_rr(g, C_BTN_HOV, b.close.x, b.close.y, b.close.width, b.close.height, 5.0 * sc); }
            draw_icon_close(g, b.close.x + b.close.width / 2.0, b.close.y + b.close.height / 2.0, 4.4 * sc, if hover == Hit::Close { C_TEXT_W } else { C_TEXT_M }, 1.6 * sc);

            // Clean icon-only tab bar (5 tabs: Home, Chess, Cheats, Mods, Settings)
            let tab_defs = [
                (0u8, Hit::TabHome), (1u8, Hit::TabChess), (2u8, Hit::TabCheats),
                (3u8, Hit::TabMods), (4u8, Hit::TabSettings),
            ];
            for (i, (idx, h)) in tab_defs.iter().enumerate() {
                let rc = b.tabs[i];
                let active = s.active_tab == *idx;
                if active {
                    fill_rr(g, th.on_bg, rc.x + 8.0 * sc, rc.y + 4.0 * sc, rc.width - 16.0 * sc, rc.height - 8.0 * sc, 5.0 * sc);
                }
                let col = if active { th.accent_hi } else if hover == *h { th.text_p } else { th.text_m };
                let icx = rc.x + rc.width / 2.0;
                let icy = rc.y + rc.height / 2.0;
                match *idx {
                    0 => draw_icon_home(g, icx, icy, 6.2 * sc, col, 1.5 * sc),
                    1 => draw_icon_chess(g, icx, icy, 6.4 * sc, col),
                    2 => draw_icon_bolt(g, icx, icy, 6.4 * sc, col),
                    3 => draw_icon_mods(g, icx, icy, 6.2 * sc, col, 1.5 * sc),
                    _ => draw_icon_gear(g, icx, icy, 6.2 * sc, col, 1.45 * sc),
                }
                if active {
                    line(g, th.accent, 2.0 * sc, rc.x + 12.0 * sc, rc.y + rc.height - 1.5 * sc, rc.x + rc.width - 12.0 * sc, rc.y + rc.height - 1.5 * sc);
                }
            }

            let body_top = head_h + tabs_h;
            if s.active_tab == 0 {
                let bg = if s.enabled { C_GREEN } else if hover == Hit::HeroToggle { C_BTN_HOV } else { C_BTN };
                let bd = if s.enabled { C_GREEN_SH } else { C_BORDER };
                fill_rr(g, bg, b.hero.x, b.hero.y, b.hero.width, b.hero.height, 6.0 * sc);
                stroke_rr(g, bd, 1.0, b.hero.x, b.hero.y, b.hero.width, b.hero.height, 6.0 * sc);
                text(g, if s.enabled { "Active \u{2014} Pause" } else { "Paused \u{2014} Enable" }, 11.2 * sc, true, if s.enabled { C_TEXT_W } else { C_TEXT_S }, b.hero.x, b.hero.y, b.hero.width, b.hero.height, 1);

                let cy = b.hero.y + b.hero.height + 9.0 * sc;
                fill_rr(g, C_CARD, pad, cy, fw - pad * 2.0, 50.0 * sc, 6.0 * sc);
                stroke_rr(g, C_BORDER, 1.0, pad, cy, fw - pad * 2.0, 50.0 * sc, 6.0 * sc);
                let site_lbl = if s.site.is_empty() { "Idle" } else { s.site.as_str() };
                for (ri, k, v, vc) in [
                    (0, "Site", site_lbl, C_TEXT_P),
                    (1, "Version", &format!("v{CURRENT_VERSION} ({})", s.update_channel.label()), C_TEXT_S),
                    (2, "Stealth", if s.hide_shot || s.hide_rec { "Capture-Hidden" } else { "Visible" }, if s.hide_shot || s.hide_rec { C_GREEN_HI } else { C_ORANGE }),
                ] {
                    let ry = cy + 2.5 * sc + ri as f32 * 15.0 * sc;
                    text(g, k, 9.5 * sc, false, C_TEXT_M, pad + 9.0 * sc, ry, 80.0 * sc, 15.0 * sc, 0);
                    text(g, v, 9.5 * sc, true, vc, pad + 90.0 * sc, ry, fw - pad * 2.0 - 99.0 * sc, 15.0 * sc, 2);
                }

                // Discord RPC toggle (default ON)
                fill_rr(g, if s.discord_rpc { C_ON_G_BG } else if hover == Hit::DiscordRpcToggle { C_BTN_HOV } else { C_CARD }, b.discord_rpc.x, b.discord_rpc.y, b.discord_rpc.width, b.discord_rpc.height, 5.0 * sc);
                stroke_rr(g, if s.discord_rpc { C_ON_G_BD } else { C_BORDER }, 1.0, b.discord_rpc.x, b.discord_rpc.y, b.discord_rpc.width, b.discord_rpc.height, 5.0 * sc);
                text(g, "Discord RPC", 9.8 * sc, true, if s.discord_rpc { C_GREEN_HI } else { C_TEXT_S }, b.discord_rpc.x + 10.0 * sc, b.discord_rpc.y, 160.0 * sc, b.discord_rpc.height, 0);
                let dr_sw_w = 30.0 * sc;
                let dr_sw_h = 15.0 * sc;
                let dr_sw_x = b.discord_rpc.x + b.discord_rpc.width - dr_sw_w - 7.0 * sc;
                let dr_sw_y = b.discord_rpc.y + (b.discord_rpc.height - dr_sw_h) / 2.0;
                fill_rr(g, if s.discord_rpc { C_GREEN } else { C_TRACK }, dr_sw_x, dr_sw_y, dr_sw_w, dr_sw_h, 7.5 * sc);
                let dr_kx = if s.discord_rpc { dr_sw_x + dr_sw_w - 13.0 * sc } else { dr_sw_x + 2.0 * sc };
                fill_circle(g, C_TEXT_W, dr_kx, dr_sw_y + 2.0 * sc, 11.0 * sc, 11.0 * sc);

                // Neutral / Green Check For Update button + icon-only channel switch (nightly / releases)
                fill_rr(g, if s.update_busy { C_ON_G_BG } else if hover == Hit::CheckUpdate { C_BTN_HOV } else { C_BTN }, b.check_update.x, b.check_update.y, b.check_update.width, b.check_update.height, 5.0 * sc);
                stroke_rr(g, if s.update_busy { C_ON_G_BD } else { C_BORDER }, 1.0, b.check_update.x, b.check_update.y, b.check_update.width, b.check_update.height, 5.0 * sc);
                text(g, if s.update_busy { "Checking\u{2026}" } else { "Check For Update" }, 10.2 * sc, true, if s.update_busy { C_GREEN_HI } else { C_TEXT_P }, b.check_update.x, b.check_update.y, b.check_update.width, b.check_update.height, 1);

                let is_nightly = s.update_channel == crate::updater::UpdateChannel::Nightly;
                fill_rr(g, if hover == Hit::UpdateChannelToggle { C_BTN_HOV } else if !is_nightly { C_ON_G_BG } else { C_BTN }, b.update_channel.x, b.update_channel.y, b.update_channel.width, b.update_channel.height, 5.0 * sc);
                stroke_rr(g, if !is_nightly { C_ON_G_BD } else { C_BORDER }, 1.0, b.update_channel.x, b.update_channel.y, b.update_channel.width, b.update_channel.height, 5.0 * sc);
                draw_icon_channel(g, b.update_channel.x + b.update_channel.width / 2.0, b.update_channel.y + b.update_channel.height / 2.0, 6.2 * sc, if !is_nightly { C_GREEN_HI } else { C_TEXT_S }, 1.4 * sc, is_nightly);

                fill_rr(g, if hover == Hit::Website { C_ON_G_BG } else { C_BTN }, b.website.x, b.website.y, b.website.width, b.website.height, 5.0 * sc);
                stroke_rr(g, if hover == Hit::Website { C_ON_G_BD } else { C_BORDER }, 1.0, b.website.x, b.website.y, b.website.width, b.website.height, 5.0 * sc);
                draw_icon_globe(g, b.website.x + b.website.width / 2.0, b.website.y + b.website.height / 2.0, 6.2 * sc, if hover == Hit::Website { C_GREEN_HI } else { C_TEXT_S }, 1.35 * sc);

                text(g, &s.update_status, 9.0 * sc, false, C_TEXT_M, pad, b.check_update.y + b.check_update.height + 4.0 * sc, fw - pad * 2.0, 15.0 * sc, 1);

                line(g, C_DIV, 1.0, pad, fh - 28.0 * sc, fw - pad, fh - 28.0 * sc);
                text(g, "Made by 7r1ft", 10.2 * sc, true, C_GREEN_HI, pad, fh - 24.0 * sc, fw - pad * 2.0, 18.0 * sc, 1);
            } else if s.active_tab == 1 {
                let bg = if s.move_class { C_ON_G_BG } else if hover == Hit::MoveClassToggle { C_BTN_HOV } else { C_BTN };
                let bd = if s.move_class { C_ON_G_BD } else { C_BORDER };
                fill_rr(g, bg, b.move_class.x, b.move_class.y, b.move_class.width, b.move_class.height, 5.0 * sc);
                stroke_rr(g, bd, 1.0, b.move_class.x, b.move_class.y, b.move_class.width, b.move_class.height, 5.0 * sc);
                text(g, if s.move_class { "Move Classification: ON" } else { "Move Classification: OFF" }, 10.6 * sc, true, if s.move_class { C_GREEN_HI } else { C_TEXT_S }, b.move_class.x, b.move_class.y, b.move_class.width, b.move_class.height, 1);

                let sy = b.move_class.y + b.move_class.height + 8.0 * sc;
                text(g, &format!("{} \u{00B7} {} \u{00B7} {}", s.my_color, s.phase, s.material), 9.6 * sc, false, C_TEXT_S, pad, sy, 185.0 * sc, 16.0 * sc, 0);
                text(g, &format!("{}% acc", s.accuracy), 10.0 * sc, true, C_GREEN_HI, pad + 185.0 * sc, sy, fw - pad * 2.0 - 185.0 * sc, 16.0 * sc, 2);

                let ab_y = sy + 19.0 * sc;
                fill_rr(g, C_TRACK, pad, ab_y, fw - pad * 2.0, 4.5 * sc, 2.0 * sc);
                fill_rr(g, C_GREEN, pad, ab_y, (fw - pad * 2.0) * (s.accuracy.clamp(0, 100) as f32 / 100.0), 4.5 * sc, 2.0 * sc);

                let chip_y = ab_y + 10.0 * sc;
                let items = [
                    ("!!", s.counts.brilliant, C_TEAL),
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
                if let Some(cfg_idx) = s.mod_cfg_idx {
                    if let Some(m) = s.mods.get(cfg_idx) {
                        // Minecraft Mod Menu-style Config Screen
                        fill_rr(g, if hover == Hit::CfgBack { C_BTN_HOV } else { C_BTN }, b.cfg_back.x, b.cfg_back.y, b.cfg_back.width, b.cfg_back.height, 4.0 * sc);
                        draw_icon_back(g, b.cfg_back.x + b.cfg_back.width / 2.0, b.cfg_back.y + b.cfg_back.height / 2.0, 5.5 * sc, C_TEXT_P, 1.5 * sc);
                        text(g, &format!("{} Config", m.name), 11.2 * sc, true, C_TEXT_W, b.cfg_back.x + 32.0 * sc, b.cfg_back.y, fw - pad * 2.0 - 32.0 * sc, b.cfg_back.height, 0);
                        line(g, C_DIV, 1.0, pad, body_top + 35.0 * sc, fw - pad, body_top + 35.0 * sc);

                        // Row 1: Theme / File / Preset
                        fill_rr(g, C_CARD, pad, body_top + 40.0 * sc, fw - pad * 2.0, 30.0 * sc, 5.0 * sc);
                        text(g, &m.cfg_label, 9.8 * sc, false, C_TEXT_S, pad + 9.0 * sc, body_top + 40.0 * sc, 110.0 * sc, 30.0 * sc, 0);
                        fill_rr(g, if hover == Hit::CfgPrimary { C_BTN_HOV } else { C_BTN }, b.cfg_primary.x, b.cfg_primary.y, b.cfg_primary.width, b.cfg_primary.height, 4.0 * sc);
                        stroke_rr(g, C_BORDER, 1.0, b.cfg_primary.x, b.cfg_primary.y, b.cfg_primary.width, b.cfg_primary.height, 4.0 * sc);
                        let p_lbl = if m.cfg_kind == "riv" || m.cfg_kind == "file" { "Browse\u{2026}" } else { &m.cfg_value };
                        text(g, p_lbl, 9.2 * sc, true, C_GREEN_HI, b.cfg_primary.x, b.cfg_primary.y, b.cfg_primary.width, b.cfg_primary.height, 1);

                        // Row 2: Numeric Slider (- [bar] +)
                        fill_rr(g, C_CARD, pad, body_top + 76.0 * sc, fw - pad * 2.0, 32.0 * sc, 5.0 * sc);
                        text(g, &format!("{}: {}", m.slider_label, m.slider_val), 9.6 * sc, false, C_TEXT_S, pad + 9.0 * sc, body_top + 76.0 * sc, 150.0 * sc, 32.0 * sc, 0);
                        fill_rr(g, if hover == Hit::CfgSliderMinus { C_BTN_HOV } else { C_BTN }, b.cfg_minus.x, b.cfg_minus.y, b.cfg_minus.width, b.cfg_minus.height, 4.0 * sc);
                        text(g, "\u{2212}", 11.0 * sc, true, C_TEXT_P, b.cfg_minus.x, b.cfg_minus.y, b.cfg_minus.width, b.cfg_minus.height, 1);
                        let bar_x = b.cfg_minus.x + b.cfg_minus.width + 5.0 * sc;
                        let bar_w = (b.cfg_plus.x - 5.0 * sc) - bar_x;
                        let frac = ((m.slider_val - m.slider_min) as f32 / (m.slider_max - m.slider_min).max(1) as f32).clamp(0.0, 1.0);
                        fill_rr(g, C_TRACK, bar_x, body_top + 90.0 * sc, bar_w, 4.0 * sc, 2.0 * sc);
                        fill_rr(g, C_GREEN, bar_x, body_top + 90.0 * sc, bar_w * frac, 4.0 * sc, 2.0 * sc);
                        fill_rr(g, if hover == Hit::CfgSliderPlus { C_BTN_HOV } else { C_BTN }, b.cfg_plus.x, b.cfg_plus.y, b.cfg_plus.width, b.cfg_plus.height, 4.0 * sc);
                        text(g, "+", 11.0 * sc, true, C_TEXT_P, b.cfg_plus.x, b.cfg_plus.y, b.cfg_plus.width, b.cfg_plus.height, 1);

                        // Row 3 & 4: Boolean switches
                        for (ry, lbl, val, rc) in [
                            (body_top + 114.0 * sc, &m.bool1_label, m.bool1, b.cfg_b1),
                            (body_top + 150.0 * sc, &m.bool2_label, m.bool2, b.cfg_b2),
                        ] {
                            fill_rr(g, C_CARD, pad, ry, fw - pad * 2.0, 32.0 * sc, 5.0 * sc);
                            text(g, lbl, 9.8 * sc, false, C_TEXT_S, pad + 9.0 * sc, ry, 180.0 * sc, 32.0 * sc, 0);
                            fill_rr(g, if val { C_GREEN } else { C_TRACK }, rc.x, rc.y, rc.width, rc.height, 9.0 * sc);
                            let kx = if val { rc.x + rc.width - 15.0 * sc } else { rc.x + 3.0 * sc };
                            fill_circle(g, C_TEXT_W, kx, rc.y + 3.0 * sc, 12.0 * sc, 12.0 * sc);
                        }

                        // Footer: Reset & Done
                        fill_rr(g, if hover == Hit::CfgReset { C_BTN_HOV } else { C_BTN }, b.cfg_reset.x, b.cfg_reset.y, b.cfg_reset.width, b.cfg_reset.height, 5.0 * sc);
                        stroke_rr(g, C_BORDER, 1.0, b.cfg_reset.x, b.cfg_reset.y, b.cfg_reset.width, b.cfg_reset.height, 5.0 * sc);
                        text(g, "Reset Defaults", 9.8 * sc, true, C_TEXT_S, b.cfg_reset.x, b.cfg_reset.y, b.cfg_reset.width, b.cfg_reset.height, 1);

                        fill_rr(g, if hover == Hit::CfgDone { C_GREEN_HI } else { C_GREEN }, b.cfg_done.x, b.cfg_done.y, b.cfg_done.width, b.cfg_done.height, 5.0 * sc);
                        text(g, "Save & Done", 9.8 * sc, true, C_TEXT_W, b.cfg_done.x, b.cfg_done.y, b.cfg_done.width, b.cfg_done.height, 1);
                    }
                } else {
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
                    if b.mod_rows.is_empty() {
                        text(g, "No JS mods added yet", 9.6 * sc, false, C_TEXT_M, pad, body_top + 42.0 * sc, fw - pad * 2.0, 26.0 * sc, 1);
                    }
                    let mut my = body_top + 34.0 * sc;
                    for (idx, tog_r, cfg_r, del_r) in &b.mod_rows {
                        let m = &s.mods[*idx];
                        fill_rr(g, C_CARD, pad, my, fw - pad * 2.0, 42.0 * sc, 5.0 * sc);
                        stroke_rr(g, if m.enabled { C_ON_G_BD } else { C_BORDER }, 1.0, pad, my, fw - pad * 2.0, 42.0 * sc, 5.0 * sc);
                        text(g, &m.name, 10.0 * sc, true, if m.enabled { C_TEXT_W } else { C_TEXT_P }, pad + 8.0 * sc, my + 4.0 * sc, tog_r.x - pad - 12.0 * sc, 16.0 * sc, 0);
                        text(g, &m.desc, 8.6 * sc, false, C_TEXT_M, pad + 8.0 * sc, my + 21.0 * sc, tog_r.x - pad - 12.0 * sc, 15.0 * sc, 0);
                        fill_rr(g, if m.enabled { C_GREEN } else { C_TRACK }, tog_r.x, tog_r.y, tog_r.width, tog_r.height, 9.0 * sc);
                        let kx = if m.enabled { tog_r.x + tog_r.width - 15.0 * sc } else { tog_r.x + 3.0 * sc };
                        fill_circle(g, C_TEXT_W, kx, tog_r.y + 3.0 * sc, 12.0 * sc, 12.0 * sc);
                        fill_rr(g, if hover == Hit::ModConfig(*idx) { C_BTN_HOV } else { C_BTN }, cfg_r.x, cfg_r.y, cfg_r.width, cfg_r.height, 4.0 * sc);
                        draw_icon_gear(g, cfg_r.x + cfg_r.width / 2.0, cfg_r.y + cfg_r.height / 2.0, 5.0 * sc, C_TEXT_S, 1.3 * sc);
                        fill_rr(g, if hover == Hit::ModDelete(*idx) { C_ON_R_BG } else { C_BTN }, del_r.x, del_r.y, del_r.width, del_r.height, 4.0 * sc);
                        draw_icon_trash(g, del_r.x + del_r.width / 2.0, del_r.y + del_r.height / 2.0, 4.8 * sc, if hover == Hit::ModDelete(*idx) { C_RED } else { C_TEXT_M }, 1.3 * sc);
                        my += 48.0 * sc;
                    }
                    // Small rounded square button with drawn plus icon (no text)
                    fill_rr(g, if hover == Hit::ModAdd { C_ON_G_BG } else { C_BTN }, b.mod_add.x, b.mod_add.y, b.mod_add.width, b.mod_add.height, 7.0 * sc);
                    stroke_rr(g, if hover == Hit::ModAdd { C_ON_G_BD } else { C_BORDER }, 1.0, b.mod_add.x, b.mod_add.y, b.mod_add.width, b.mod_add.height, 7.0 * sc);
                    draw_icon_plus(g, b.mod_add.x + b.mod_add.width / 2.0, b.mod_add.y + b.mod_add.height / 2.0, 5.5 * sc, C_GREEN_HI, 1.8 * sc);
                }
            } else if s.active_tab == 4 {
                // Settings tab: 2x3 visual theme swatch picker (+ custom loader), Text Size, UI Size, Tabs Only, Reset
                text(g, "Themes", 9.6 * sc * tx_scale, true, th.text_m, pad + 2.0 * sc, body_top + 7.0 * sc, 120.0 * sc, 20.0 * sc, 0);
                fill_rr(g, if hover == Hit::SetThemeCustom { th.on_bg } else { th.btn }, b.set_custom.x, b.set_custom.y, b.set_custom.width, b.set_custom.height, 4.0 * sc);
                stroke_rr(g, th.border, 1.0, b.set_custom.x, b.set_custom.y, b.set_custom.width, b.set_custom.height, 4.0 * sc);
                draw_icon_plus(g, b.set_custom.x + b.set_custom.width / 2.0, b.set_custom.y + b.set_custom.height / 2.0, 4.2 * sc, th.accent_hi, 1.45 * sc);

                let short_names = ["Chess", "Lichess", "Duolingo", "Solar Dk", "Solar Lt", "Catpuc."];
                for i in 0..6 {
                    let rc = b.set_themes[i];
                    let tp = crate::theme::THEMES[i];
                    let active = s.custom_theme_path.is_empty() && s.theme_idx == i;
                    fill_rr(g, if active { th.on_bg } else if hover == Hit::SetTheme(i) { th.btn_hov } else { th.card }, rc.x, rc.y, rc.width, rc.height, 4.0 * sc);
                    stroke_rr(g, if active { tp.accent } else { th.border }, if active { 1.4 } else { 1.0 }, rc.x, rc.y, rc.width, rc.height, 4.0 * sc);
                    // Color swatch dot (bg + accent)
                    fill_circle(g, tp.bg, rc.x + 5.0 * sc, rc.y + 5.5 * sc, 11.0 * sc, 11.0 * sc);
                    fill_circle(g, tp.accent, rc.x + 7.5 * sc, rc.y + 8.0 * sc, 6.0 * sc, 6.0 * sc);
                    text(g, short_names[i], 8.6 * sc * tx_scale, active, if active { th.text_w } else { th.text_p }, rc.x + 19.0 * sc, rc.y, rc.width - 21.0 * sc, rc.height, 0);
                }

                // Text Size stepper
                fill_rr(g, th.card, pad, body_top + 90.0 * sc, fw - pad * 2.0, 32.0 * sc, 5.0 * sc);
                stroke_rr(g, th.border, 1.0, pad, body_top + 90.0 * sc, fw - pad * 2.0, 32.0 * sc, 5.0 * sc);
                text(g, "Text Size", 9.8 * sc * tx_scale, true, th.text_s, pad + 9.0 * sc, body_top + 90.0 * sc, 120.0 * sc, 32.0 * sc, 0);
                fill_rr(g, if hover == Hit::SetTextMinus { th.btn_hov } else { th.btn }, b.set_text_m.x, b.set_text_m.y, b.set_text_m.width, b.set_text_m.height, 4.0 * sc);
                text(g, "\u{2212}", 10.5 * sc, true, th.text_p, b.set_text_m.x, b.set_text_m.y, b.set_text_m.width, b.set_text_m.height, 1);
                text(g, &format!("{}%", s.text_pct), 9.4 * sc, true, th.accent_hi, b.set_text_m.x + 20.0 * sc, b.set_text_m.y, 42.0 * sc, b.set_text_m.height, 1);
                fill_rr(g, if hover == Hit::SetTextPlus { th.btn_hov } else { th.btn }, b.set_text_p.x, b.set_text_p.y, b.set_text_p.width, b.set_text_p.height, 4.0 * sc);
                text(g, "+", 10.5 * sc, true, th.text_p, b.set_text_p.x, b.set_text_p.y, b.set_text_p.width, b.set_text_p.height, 1);

                // Interface Size stepper
                fill_rr(g, th.card, pad, body_top + 126.0 * sc, fw - pad * 2.0, 32.0 * sc, 5.0 * sc);
                stroke_rr(g, th.border, 1.0, pad, body_top + 126.0 * sc, fw - pad * 2.0, 32.0 * sc, 5.0 * sc);
                text(g, "UI Size", 9.8 * sc * tx_scale, true, th.text_s, pad + 9.0 * sc, body_top + 126.0 * sc, 120.0 * sc, 32.0 * sc, 0);
                fill_rr(g, if hover == Hit::SetUiMinus { th.btn_hov } else { th.btn }, b.set_ui_m.x, b.set_ui_m.y, b.set_ui_m.width, b.set_ui_m.height, 4.0 * sc);
                text(g, "\u{2212}", 10.5 * sc, true, th.text_p, b.set_ui_m.x, b.set_ui_m.y, b.set_ui_m.width, b.set_ui_m.height, 1);
                text(g, &format!("{}%", s.ui_pct), 9.4 * sc, true, th.accent_hi, b.set_ui_m.x + 20.0 * sc, b.set_ui_m.y, 42.0 * sc, b.set_ui_m.height, 1);
                fill_rr(g, if hover == Hit::SetUiPlus { th.btn_hov } else { th.btn }, b.set_ui_p.x, b.set_ui_p.y, b.set_ui_p.width, b.set_ui_p.height, 4.0 * sc);
                text(g, "+", 10.5 * sc, true, th.text_p, b.set_ui_p.x, b.set_ui_p.y, b.set_ui_p.width, b.set_ui_p.height, 1);

                // Supported Tabs Only toggle
                fill_rr(g, th.card, pad, body_top + 162.0 * sc, fw - pad * 2.0, 32.0 * sc, 5.0 * sc);
                stroke_rr(g, th.border, 1.0, pad, body_top + 162.0 * sc, fw - pad * 2.0, 32.0 * sc, 5.0 * sc);
                text(g, "Chess Tabs Only", 9.8 * sc * tx_scale, true, th.text_s, pad + 9.0 * sc, body_top + 162.0 * sc, 180.0 * sc, 32.0 * sc, 0);
                fill_rr(g, if s.supported_tabs_only { th.accent } else { th.track }, b.set_tabs_only.x, b.set_tabs_only.y, b.set_tabs_only.width, b.set_tabs_only.height, 9.0 * sc);
                let st_kx = if s.supported_tabs_only { b.set_tabs_only.x + b.set_tabs_only.width - 15.0 * sc } else { b.set_tabs_only.x + 3.0 * sc };
                fill_circle(g, C_TEXT_W, st_kx, b.set_tabs_only.y + 3.0 * sc, 12.0 * sc, 12.0 * sc);

                // Reset Settings
                fill_rr(g, if hover == Hit::SetReset { th.btn_hov } else { th.btn }, b.set_reset.x, b.set_reset.y, b.set_reset.width, b.set_reset.height, 5.0 * sc);
                stroke_rr(g, th.border, 1.0, b.set_reset.x, b.set_reset.y, b.set_reset.width, b.set_reset.height, 5.0 * sc);
                text(g, "Reset Settings", 9.8 * sc * tx_scale, true, th.text_s, b.set_reset.x, b.set_reset.y, b.set_reset.width, b.set_reset.height, 1);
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
                for (on, lbl, rc, h, obg, obd, otx) in [
                    (s.show_opp, "Opp Arrows", b.opp, Hit::OppToggle, C_ON_O_BG, C_ON_O_BD, C_ORANGE),
                    (s.show_arrows, "Arrows", b.arrows, Hit::ArrowsToggle, C_ON_G_BG, C_ON_G_BD, C_GREEN_HI),
                    (s.hide_shot, "Hide Shot", b.shot, Hit::HideShot, C_ON_R_BG, C_ON_R_BD, C_RED),
                    (s.hide_rec, "Hide Rec", b.rec, Hit::HideRec, C_ON_R_BG, C_ON_R_BD, C_RED),
                ] {
                    fill_rr(g, if on { obg } else if hover == h { C_BTN_HOV } else { C_BTN }, rc.x, rc.y, rc.width, rc.height, 5.0 * sc);
                    stroke_rr(g, if on { obd } else { C_BORDER }, 1.0, rc.x, rc.y, rc.width, rc.height, 5.0 * sc);
                    text(g, lbl, 9.6 * sc, true, if on { otx } else { C_TEXT_S }, rc.x + 10.0 * sc, rc.y, rc.width - 24.0 * sc, rc.height, 0);
                    fill_circle(g, if on { otx } else { 0xFF5A5853 }, rc.x + rc.width - 12.0 * sc, rc.y + rc.height / 2.0 - 3.0 * sc, 6.0 * sc, 6.0 * sc);
                }

                let mut y = body_top + ctrl_h + 3.0 * sc;
                line(g, C_DIV, 1.0, 0.0, y, fw, y);
                if s.show_eval {
                    let bar_h = 4.5 * sc;
                    let ex = pad;
                    let ew = fw - pad * 2.0;
                    let ey = y + 3.0 * sc;
                    fill_rr(g, 0xFF191815, ex, ey, ew, bar_h, 2.2 * sc);
                    let w_pct = (s.eval_white_pct / 100.0).clamp(0.04, 0.96) as f32;
                    fill_rr(g, 0xFFEEEED2, ex, ey, ew * w_pct, bar_h, 2.2 * sc);
                    line(g, C_GREEN, 1.0, ex + ew * 0.5, ey, ex + ew * 0.5, ey + bar_h);
                    y += bar_h + 7.0 * sc;
                }
                if !s.opp_notify.is_empty() && s.enabled {
                    fill_rr(g, C_ON_O_BG, pad, y + 2.0 * sc, fw - pad * 2.0, 21.0 * sc, 4.0 * sc);
                    text(g, &s.opp_notify, 9.4 * sc, true, C_ORANGE, pad + 7.0 * sc, y + 2.0 * sc, fw - pad * 2.0 - 14.0 * sc, 21.0 * sc, 0);
                    y += 26.0 * sc;
                }
                if !s.enabled || s.rows.is_empty() {
                    let msg = if !s.enabled { "Cheats paused \u{2014} enable in Home tab" } else if s.status.is_empty() { "Analysing position\u{2026}" } else { &s.status };
                    text(g, msg, 10.0 * sc, false, C_TEXT_M, pad, y + 8.0 * sc, fw - pad * 2.0, 22.0 * sc, 0);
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
                        text(g, &r.mv, 12.0 * sc, true, if r.best { C_GREEN_HI } else { C_TEXT_P }, pad + 24.0 * sc, y + 3.0 * sc, 114.0 * sc, 18.0 * sc, 0);
                        text(g, &r.eval, 10.2 * sc, true, C_TEXT_S, fw - pad - 90.0 * sc, y + 3.0 * sc, 50.0 * sc, 18.0 * sc, 2);
                        text(g, &r.pct, 10.2 * sc, true, C_TEXT_P, fw - pad - 38.0 * sc, y + 3.0 * sc, 34.0 * sc, 18.0 * sc, 2);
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
                    text(g, lbl, 9.0 * sc, true, if on { C_GREEN_HI } else { C_TEXT_S }, rc.x, rc.y, rc.width, rc.height, 1);
                }
                if !s.note.is_empty() {
                    text(g, &s.note, 9.2 * sc, false, C_TEXT_M, pad, b.human.y + b.human.height + 4.0 * sc, fw - pad * 2.0, 16.0 * sc, 0);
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
            // Pure floating icon — zero outer container/border
            let fsz = sz as f32;
            let pad_i = (if hover { 1.0 } else { 2.5 }) * d_scale as f32;
            draw_unchess_logo(g, pad_i, pad_i, fsz - pad_i * 2.0, s.enabled);
        }
        present(hwnd, surf.dc, scr, sz, sz);
    }
    ReleaseDC(null_mut(), scr);
}
