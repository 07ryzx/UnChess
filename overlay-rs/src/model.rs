use crate::json::{self, Value};

#[derive(Clone, Debug)]
pub struct Arrow {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub color: u32,
    pub width: f64,
    pub opacity: f64,
}

#[derive(Clone, Debug)]
pub struct PanelRow {
    pub rank: i32,
    pub mv: String,
    pub eval: String,
    pub percent: String,
    pub continuation: String,
    pub best: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MoveBadge {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub color: u32,
    pub key: String,
    pub symbol: String,
}

#[derive(Clone, Debug)]
pub struct OverlayState {
    pub visible: bool,
    pub fab_visible: bool,
    pub enabled: bool,
    pub show_opponent_arrows: bool,
    pub hide_screenshot: bool,
    pub hide_record: bool,
    pub move_class_enabled: bool,
    pub show_arrows: bool,
    pub show_eval_bar: bool,
    pub show_pv: bool,
    pub best_only: bool,
    pub search_depth: i32,
    pub human_elo: i32, // 0 = Max Engine, 1200, 1600, 2000
    pub book_cat: crate::book::BookCategory,
    pub book_idx: usize,
    pub book_picker_open: bool,
    pub coach_blocked: bool,
    pub current_fen: String,
    pub my_turn: bool,
    pub accuracy: i32,
    pub eval_white_pct: f64,
    pub dpr: f64,
    pub panel_x: f64,
    pub panel_y: f64,
    pub panel_width: f64,
    pub fab_x: f64,
    pub fab_y: f64,
    pub active_tab: String,
    pub my_color_label: String,
    pub phase_label: String,
    pub material_label: String,
    pub opp_notify: String,
    pub head_eval: String,
    pub subtitle: String,
    pub status_text: String,
    pub note: String,
    pub rows: Vec<PanelRow>,
    pub arrows: Vec<Arrow>,
    pub move_badge: MoveBadge,
    pub revision: u64,
}

impl Default for OverlayState {
    fn default() -> Self {
        Self {
            visible: false,
            fab_visible: true,
            enabled: true,
            show_opponent_arrows: false,
            hide_screenshot: true,
            hide_record: true,
            move_class_enabled: true,
            show_arrows: true,
            show_eval_bar: true,
            show_pv: true,
            best_only: false,
            search_depth: 7,
            human_elo: 1600,
            book_cat: crate::book::BookCategory::Auto,
            book_idx: 0,
            book_picker_open: false,
            coach_blocked: false,
            current_fen: String::new(),
            my_turn: true,
            accuracy: 100,
            eval_white_pct: 50.0,
            dpr: 1.0,
            panel_x: 0.0,
            panel_y: 0.0,
            panel_width: 286.0,
            fab_x: 20.0,
            fab_y: 120.0,
            active_tab: "cheats".to_string(),
            my_color_label: "White".to_string(),
            phase_label: "Opening".to_string(),
            material_label: "Even".to_string(),
            opp_notify: String::new(),
            head_eval: String::new(),
            subtitle: String::new(),
            status_text: String::new(),
            note: String::new(),
            rows: Vec::new(),
            arrows: Vec::new(),
            move_badge: MoveBadge::default(),
            revision: 0,
        }
    }
}

fn s(v: Option<&Value>, dflt: &str) -> String {
    v.and_then(|x| x.as_str()).unwrap_or(dflt).to_string()
}

fn f(v: Option<&Value>, dflt: f64) -> f64 {
    v.and_then(|x| x.as_f64()).unwrap_or(dflt)
}

fn b(v: Option<&Value>, dflt: bool) -> bool {
    v.and_then(|x| x.as_bool()).unwrap_or(dflt)
}

pub fn parse_state(body: &str, current: &OverlayState, lock_tab: Option<&str>) -> Option<OverlayState> {
    let root = json::parse(body)?;
    if !matches!(root, Value::Obj(_)) {
        return None;
    }

    let mut next = OverlayState::default();
    next.visible = b(root.get("visible"), false);
    next.fab_visible = b(root.get("fabVisible"), true);
    next.enabled = b(root.get("enabled"), true);
    next.show_opponent_arrows = b(root.get("showOpponentArrows"), false);
    next.hide_screenshot = b(root.get("hideScreenshot"), true);
    next.hide_record = b(root.get("hideRecord"), true);
    next.move_class_enabled = b(root.get("moveClassEnabled"), true);
    next.show_arrows = b(root.get("showArrows"), true);
    next.show_eval_bar = b(root.get("showEvalBar"), true);
    next.coach_blocked = b(root.get("coachBlocked"), false);
    next.my_turn = b(root.get("myTurn"), true);
    next.accuracy = f(root.get("accuracy"), 100.0) as i32;
    next.eval_white_pct = f(root.get("evalWhitePct"), 50.0);
    next.dpr = f(root.get("dpr"), 1.0);
    next.panel_x = f(root.get("panelX"), 0.0);
    next.panel_y = f(root.get("panelY"), 0.0);
    next.panel_width = f(root.get("panelWidth"), 286.0).max(260.0);
    next.fab_x = f(root.get("fabX"), 20.0);
    next.fab_y = f(root.get("fabY"), 120.0);

    let incoming_tab = s(root.get("activeTab"), "cheats");
    if let Some(locked) = lock_tab {
        next.active_tab = locked.to_string();
    } else if matches!(incoming_tab.as_str(), "home" | "chess" | "cheats") {
        next.active_tab = incoming_tab;
    } else {
        next.active_tab = current.active_tab.clone();
    }

    next.my_color_label = s(root.get("myColorLabel"), "White");
    next.phase_label = s(root.get("phaseLabel"), "Opening");
    next.material_label = s(root.get("materialLabel"), "Even");
    next.opp_notify = s(root.get("oppNotify"), "");
    next.head_eval = s(root.get("headEval"), "");
    next.subtitle = s(root.get("subtitle"), "");
    next.status_text = s(root.get("statusText"), "");
    next.note = s(root.get("note"), "");

    if let Some(arr) = root.get("rows").and_then(|v| v.as_arr()) {
        for item in arr {
            if !matches!(item, Value::Obj(_)) {
                continue;
            }
            next.rows.push(PanelRow {
                rank: f(item.get("rank"), 0.0) as i32,
                mv: s(item.get("move"), ""),
                eval: s(item.get("eval"), ""),
                percent: s(item.get("percent"), ""),
                continuation: s(item.get("continuation"), ""),
                best: b(item.get("best"), false),
            });
        }
    }

    if let Some(arr) = root.get("arrows").and_then(|v| v.as_arr()) {
        for item in arr {
            if !matches!(item, Value::Obj(_)) {
                continue;
            }
            next.arrows.push(Arrow {
                x1: f(item.get("x1"), 0.0),
                y1: f(item.get("y1"), 0.0),
                x2: f(item.get("x2"), 0.0),
                y2: f(item.get("y2"), 0.0),
                color: (f(item.get("color"), 0x81b64c as f64) as i64 as u32) & 0xFFFFFF,
                width: f(item.get("width"), 4.0),
                opacity: f(item.get("opacity"), 1.0),
            });
        }
    }

    if let Some(badge) = root.get("moveBadge") {
        if matches!(badge, Value::Obj(_)) {
            next.move_badge = MoveBadge {
                active: true,
                x: f(badge.get("x"), 0.0),
                y: f(badge.get("y"), 0.0),
                radius: f(badge.get("radius"), 11.0).max(6.0),
                color: (f(badge.get("color"), 0x81b64c as f64) as i64 as u32) & 0xFFFFFF,
                key: s(badge.get("key"), "best"),
                symbol: s(badge.get("symbol"), "★"),
            };
        }
    }

    next.revision = current.revision.wrapping_add(1);
    Some(next)
}
