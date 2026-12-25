// Overlay theme presets and custom theme loader.
// Built-in: Chess, Lichess, Duolingo, Solarized Dark, Solarized Light, Catpuccino.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Theme {
    pub name: &'static str,
    pub bg: u32,
    pub head: u32,
    pub card: u32,
    pub border: u32,
    pub div: u32,
    pub btn: u32,
    pub btn_hov: u32,
    pub track: u32,
    pub accent: u32,
    pub accent_hi: u32,
    pub accent_sh: u32,
    pub on_bg: u32,
    pub text_w: u32,
    pub text_p: u32,
    pub text_s: u32,
    pub text_m: u32,
}

pub const THEMES: [Theme; 6] = [
    // Chess.com Dark (default)
    Theme {
        name: "Chess",
        bg: 0xFF24231F,
        head: 0xFF1C1B18,
        card: 0xFF2E2D28,
        border: 0xFF3E3C36,
        div: 0xFF33312C,
        btn: 0xFF35332E,
        btn_hov: 0xFF424039,
        track: 0xFF3B3933,
        accent: 0xFF81B64C,
        accent_hi: 0xFFA3D160,
        accent_sh: 0xFF4E7837,
        on_bg: 0xFF2F3E24,
        text_w: 0xFFFFFFFF,
        text_p: 0xFFEEEED2,
        text_s: 0xFFCECCC8,
        text_m: 0xFF92908C,
    },
    // Lichess Dark (sampled from lichess.org screenshot)
    Theme {
        name: "Lichess",
        bg: 0xFF161512,
        head: 0xFF12110E,
        card: 0xFF262421,
        border: 0xFF3A3733,
        div: 0xFF2E2B27,
        btn: 0xFF2B2926,
        btn_hov: 0xFF383531,
        track: 0xFF33302C,
        accent: 0xFF3692E7,
        accent_hi: 0xFF66B2FF,
        accent_sh: 0xFF1D62A3,
        on_bg: 0xFF1B2B3A,
        text_w: 0xFFFFFFFF,
        text_p: 0xFFE6E4E0,
        text_s: 0xFFBAB8B3,
        text_m: 0xFF8C8984,
    },
    // Duolingo Chess Dark (sampled from duolingo.com screenshot)
    Theme {
        name: "Duolingo",
        bg: 0xFF131F24,
        head: 0xFF0E171B,
        card: 0xFF1B2B32,
        border: 0xFF37464F,
        div: 0xFF24353E,
        btn: 0xFF202F36,
        btn_hov: 0xFF2A3E47,
        track: 0xFF243640,
        accent: 0xFF00CD9C,
        accent_hi: 0xFF3AE8BE,
        accent_sh: 0xFF009A75,
        on_bg: 0xFF12332E,
        text_w: 0xFFFFFFFF,
        text_p: 0xFFE8F4F8,
        text_s: 0xFFBCD0D8,
        text_m: 0xFF7D9BA8,
    },
    // Solarized Dark
    Theme {
        name: "Solarized Dark",
        bg: 0xFF002B36,
        head: 0xFF00212B,
        card: 0xFF073642,
        border: 0xFF164A57,
        div: 0xFF0E3F4C,
        btn: 0xFF0B3F4C,
        btn_hov: 0xFF134D5C,
        track: 0xFF10424F,
        accent: 0xFF859900,
        accent_hi: 0xFFA4BA19,
        accent_sh: 0xFF5D6B00,
        on_bg: 0xFF143C2E,
        text_w: 0xFFFDF6E3,
        text_p: 0xFFEEE8D5,
        text_s: 0xFF93A1A1,
        text_m: 0xFF657B83,
    },
    // Solarized Light
    Theme {
        name: "Solarized Light",
        bg: 0xFFFDF6E3,
        head: 0xFFEEE8D5,
        card: 0xFFF5EFDC,
        border: 0xFFD5CEBA,
        div: 0xFFE2DBCA,
        btn: 0xFFEDE6D3,
        btn_hov: 0xFFE0D8C2,
        track: 0xFFDFD7C1,
        accent: 0xFF859900,
        accent_hi: 0xFF5D6B00,
        accent_sh: 0xFF6E7F00,
        on_bg: 0xFFE4EBCB,
        text_w: 0xFF073642,
        text_p: 0xFF073642,
        text_s: 0xFF586E75,
        text_m: 0xFF839496,
    },
    // Catpuccino (Catppuccin Mocha inspired)
    Theme {
        name: "Catpuccino",
        bg: 0xFF1E1E2E,
        head: 0xFF181825,
        card: 0xFF28283C,
        border: 0xFF3E3E5B,
        div: 0xFF313244,
        btn: 0xFF313244,
        btn_hov: 0xFF45475A,
        track: 0xFF36374A,
        accent: 0xFFA6E3A1,
        accent_hi: 0xFFB8F0B4,
        accent_sh: 0xFF6DAA69,
        on_bg: 0xFF283A33,
        text_w: 0xFFCDD6F4,
        text_p: 0xFFCDD6F4,
        text_s: 0xFFBAC2DE,
        text_m: 0xFF7F849C,
    },
];

pub fn get(idx: usize) -> Theme {
    THEMES[idx % THEMES.len()]
}

pub fn load_custom_overrides(path: &str, base: Theme) -> Theme {
    let Ok(txt) = std::fs::read_to_string(path) else { return base; };
    let mut t = base;
    let parse_hex = |v: &str| -> Option<u32> {
        let h = v.trim().trim_matches(|c| c == '"' || c == ',' || c == '\'').trim_start_matches('#');
        if h.len() == 6 {
            u32::from_str_radix(h, 16).ok().map(|rgb| 0xFF000000 | rgb)
        } else if h.len() == 8 {
            u32::from_str_radix(h, 16).ok()
        } else {
            None
        }
    };
    for line in txt.lines() {
        let parts: Vec<&str> = line.splitn(2, |c| c == ':' || c == '=').collect();
        if parts.len() != 2 { continue; }
        let k = parts[0].trim().trim_matches('"').to_ascii_lowercase();
        let Some(c) = parse_hex(parts[1]) else { continue; };
        match k.as_str() {
            "bg" | "background" => t.bg = c,
            "head" | "header" => t.head = c,
            "card" => t.card = c,
            "border" => t.border = c,
            "btn" | "button" => t.btn = c,
            "accent" => { t.accent = c; t.accent_hi = c; }
            "text" | "text_p" => t.text_p = c,
            _ => {}
        }
    }
    t
}

pub fn to_json(t: &Theme, text_pct: i32, ui_pct: i32, custom_path: &str) -> String {
    let hex = |c: u32| format!("#{:06x}", c & 0x00FFFFFF);
    let cp = custom_path.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        "{{\"name\":\"{}\",\"text_pct\":{text_pct},\"ui_pct\":{ui_pct},\"custom\":\"{cp}\",\"colors\":{{\"bg\":\"{}\",\"head\":\"{}\",\"card\":\"{}\",\"border\":\"{}\",\"accent\":\"{}\",\"text\":\"{}\"}}}}",
        t.name, hex(t.bg), hex(t.head), hex(t.card), hex(t.border), hex(t.accent), hex(t.text_p)
    )
}
