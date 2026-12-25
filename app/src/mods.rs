// Persistent JS mod manager & real per-mod configuration (Mod Menu style).
// Stored in %LOCALAPPDATA%\UnChess\mods.tsv.

use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModFilter {
    All,
    Chess,
    Lichess,
    Duolingo,
}

impl ModFilter {
    pub fn label(self) -> &'static str {
        match self {
            ModFilter::All => "All",
            ModFilter::Chess => "Chess",
            ModFilter::Lichess => "Lichess",
            ModFilter::Duolingo => "Duolingo",
        }
    }

    pub fn matches(self, sites: &str) -> bool {
        if self == ModFilter::All { return true; }
        let s = sites.to_ascii_lowercase();
        match self {
            ModFilter::All => true,
            ModFilter::Chess => s.contains("chess"),
            ModFilter::Lichess => s.contains("lichess"),
            ModFilter::Duolingo => s.contains("duolingo"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ModItem {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub sites: String,
    pub enabled: bool,
    pub builtin: bool,
    pub cfg_label: String,
    pub cfg_value: String,
    pub cfg_kind: String, // "riv" | "tex" | "preset" | "file"
    pub js_path: String,
    pub slider_label: String,
    pub slider_val: i32,
    pub slider_min: i32,
    pub slider_max: i32,
    pub slider_step: i32,
    pub bool1_label: String,
    pub bool1: bool,
    pub bool2_label: String,
    pub bool2: bool,
    pub icon: String,
    pub thumb: String,
}

pub fn default_mods() -> Vec<ModItem> {
    Vec::new()
}

pub fn reset_defaults(m: &mut ModItem) {
    m.slider_val = m.slider_min;
    m.bool1 = true;
    m.bool2 = false;
}

pub fn store_path() -> Option<PathBuf> {
    let local = std::env::var("LOCALAPPDATA").ok()?;
    let dir = PathBuf::from(local).join("UnChess");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join("mods.tsv"))
}

fn clean_field(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}

pub fn load_mods() -> Vec<ModItem> {
    let Some(p) = store_path() else { return default_mods(); };
    let Ok(txt) = std::fs::read_to_string(&p) else {
        let d = default_mods();
        save_mods(&d);
        return d;
    };
    let defaults = default_mods();
    let mut out = Vec::new();
    for line in txt.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 10 { continue; }
        // Built-in mods have been removed; only load user-added JS mods.
        if parts[5] == "1" { continue; }
        let base = defaults.iter().find(|d| d.id == parts[0]);
        let slider_val = parts.get(10).and_then(|s| s.parse().ok()).unwrap_or_else(|| base.map(|b| b.slider_val).unwrap_or(0));
        let bool1 = parts.get(11).map(|s| *s == "1").unwrap_or_else(|| base.map(|b| b.bool1).unwrap_or(true));
        let bool2 = parts.get(12).map(|s| *s == "1").unwrap_or_else(|| base.map(|b| b.bool2).unwrap_or(false));
        out.push(ModItem {
            id: parts[0].into(),
            name: parts[1].into(),
            desc: parts[2].into(),
            sites: parts[3].into(),
            enabled: parts[4] == "1",
            builtin: false,
            cfg_label: parts[6].into(),
            cfg_value: parts[7].into(),
            cfg_kind: parts[8].into(),
            js_path: parts[9].into(),
            slider_label: base.map(|b| b.slider_label.clone()).unwrap_or_else(|| "Delay ms".into()),
            slider_val,
            slider_min: base.map(|b| b.slider_min).unwrap_or(0),
            slider_max: base.map(|b| b.slider_max).unwrap_or(500),
            slider_step: base.map(|b| b.slider_step).unwrap_or(50),
            bool1_label: base.map(|b| b.bool1_label.clone()).unwrap_or_else(|| "Auto-Run".into()),
            bool1,
            bool2_label: base.map(|b| b.bool2_label.clone()).unwrap_or_else(|| "Strict Mode".into()),
            bool2,
            icon: parts.get(13).map(|s| (*s).to_string()).unwrap_or_default(),
            thumb: parts.get(14).map(|s| (*s).to_string()).unwrap_or_default(),
        });
    }
    out
}

pub fn save_mods(mods: &[ModItem]) {
    let Some(p) = store_path() else { return; };
    let mut out = String::new();
    for m in mods {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            clean_field(&m.id),
            clean_field(&m.name),
            clean_field(&m.desc),
            clean_field(&m.sites),
            if m.enabled { "1" } else { "0" },
            if m.builtin { "1" } else { "0" },
            clean_field(&m.cfg_label),
            clean_field(&m.cfg_value),
            clean_field(&m.cfg_kind),
            clean_field(&m.js_path),
            m.slider_val,
            if m.bool1 { "1" } else { "0" },
            if m.bool2 { "1" } else { "0" },
            clean_field(&m.icon),
            clean_field(&m.thumb),
        ));
    }
    let _ = std::fs::write(p, out);
}

pub fn cycle_preset(m: &mut ModItem) {
    m.cfg_value = match m.id.as_str() {
        "custom_texture" => match m.cfg_value.as_str() {
            "Emerald" => "Slate".into(),
            "Slate" => "Walnut".into(),
            "Walnut" => "Ocean".into(),
            "Ocean" => "High-Contrast".into(),
            _ => "Emerald".into(),
        },
        "coords_pro" => match m.cfg_value.as_str() {
            "Bold" => "Subtle".into(),
            "Subtle" => "Outside".into(),
            _ => "Bold".into(),
        },
        "sound_pack" => match m.cfg_value.as_str() {
            "Wood" => "Classic".into(),
            "Classic" => "Crisp".into(),
            "Crisp" => "Mute".into(),
            _ => "Wood".into(),
        },
        "minimal_focus" => match m.cfg_value.as_str() {
            "Balanced" => "Strict".into(),
            "Strict" => "Zen".into(),
            _ => "Balanced".into(),
        },
        _ => m.cfg_value.clone(),
    };
}

fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

pub fn to_json(mods: &[ModItem]) -> String {
    let mut arr = Vec::new();
    for m in mods {
        if !m.enabled { continue; }
        arr.push(format!(
            "{{\"id\":\"{}\",\"name\":\"{}\",\"desc\":\"{}\",\"sites\":\"{}\",\"cfg\":\"{}\",\"kind\":\"{}\",\"val\":{},\"b1\":{},\"b2\":{},\"icon\":\"{}\",\"thumb\":\"{}\"}}",
            json_esc(&m.id),
            json_esc(&m.name),
            json_esc(&m.desc),
            json_esc(&m.sites),
            json_esc(&m.cfg_value),
            json_esc(&m.cfg_kind),
            m.slider_val,
            m.bool1,
            m.bool2,
            json_esc(&m.icon),
            json_esc(&m.thumb),
        ));
    }
    format!("{{\"mods\":[{}]}}", arr.join(","))
}

pub fn add_js_mod(mods: &mut Vec<ModItem>, path: &str) {
    let file_name = std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Custom Mod");
    let id = format!("user_{}", mods.len() + 1);
    mods.push(ModItem {
        id,
        name: file_name.to_string(),
        desc: "Custom JS mod".into(),
        sites: "chess,lichess,duolingo".into(),
        enabled: true,
        builtin: false,
        cfg_label: "Script".into(),
        cfg_value: file_name.to_string(),
        cfg_kind: "file".into(),
        js_path: path.to_string(),
        slider_label: "Delay ms".into(),
        slider_val: 0,
        slider_min: 0,
        slider_max: 500,
        slider_step: 50,
        bool1_label: "Auto-Run".into(),
        bool1: true,
        bool2_label: "Strict Mode".into(),
        bool2: false,
        icon: String::new(),
        thumb: String::new(),
    });
    save_mods(mods);
}
