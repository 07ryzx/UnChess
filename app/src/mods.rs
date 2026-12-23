// Persistent JS mod manager for UnChess.
// Stores mods and per-mod configuration in %LOCALAPPDATA%\UnChess\mods.json.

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
    pub sites: String, // comma-separated: "chess,lichess,duolingo"
    pub enabled: bool,
    pub builtin: bool,
    pub cfg_label: String,
    pub cfg_value: String,
    pub cfg_kind: String, // "riv" | "tex" | "preset" | "file" | "none"
    pub js_path: String,
}

pub fn default_mods() -> Vec<ModItem> {
    vec![
        ModItem {
            id: "custom_texture".into(),
            name: "Custom Texture".into(),
            desc: "Swap piece & board textures (image or preset theme)".into(),
            sites: "chess,lichess".into(),
            enabled: false,
            builtin: true,
            cfg_label: "Theme / Asset".into(),
            cfg_value: "Emerald".into(),
            cfg_kind: "tex".into(),
            js_path: String::new(),
        },
        ModItem {
            id: "custom_coach".into(),
            name: "Custom Coach (.riv)".into(),
            desc: "Use your own Rive (.riv) file as the Coach avatar".into(),
            sites: "chess".into(),
            enabled: false,
            builtin: true,
            cfg_label: "Rive File".into(),
            cfg_value: "None selected".into(),
            cfg_kind: "riv".into(),
            js_path: String::new(),
        },
        ModItem {
            id: "coords_pro".into(),
            name: "Coords Pro".into(),
            desc: "High-contrast board coordinates overlay".into(),
            sites: "chess,lichess".into(),
            enabled: false,
            builtin: true,
            cfg_label: "Style".into(),
            cfg_value: "Bold".into(),
            cfg_kind: "preset".into(),
            js_path: String::new(),
        },
        ModItem {
            id: "sound_pack".into(),
            name: "Sound Pack".into(),
            desc: "Custom move/capture/check audio feedback".into(),
            sites: "chess,lichess,duolingo".into(),
            enabled: false,
            builtin: true,
            cfg_label: "Preset".into(),
            cfg_value: "Wood".into(),
            cfg_kind: "preset".into(),
            js_path: String::new(),
        },
        ModItem {
            id: "minimal_focus".into(),
            name: "Minimal Focus".into(),
            desc: "Hide sidebars, banners & clutter during games".into(),
            sites: "chess,lichess,duolingo".into(),
            enabled: false,
            builtin: true,
            cfg_label: "Level".into(),
            cfg_value: "Balanced".into(),
            cfg_kind: "preset".into(),
            js_path: String::new(),
        },
    ]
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
    let mut out = Vec::new();
    for line in txt.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 10 { continue; }
        out.push(ModItem {
            id: parts[0].into(),
            name: parts[1].into(),
            desc: parts[2].into(),
            sites: parts[3].into(),
            enabled: parts[4] == "1",
            builtin: parts[5] == "1",
            cfg_label: parts[6].into(),
            cfg_value: parts[7].into(),
            cfg_kind: parts[8].into(),
            js_path: parts[9].into(),
        });
    }
    if out.is_empty() { default_mods() } else { out }
}

pub fn save_mods(mods: &[ModItem]) {
    let Some(p) = store_path() else { return; };
    let mut out = String::new();
    for m in mods {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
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
            "{{\"id\":\"{}\",\"sites\":\"{}\",\"cfg\":\"{}\",\"kind\":\"{}\"}}",
            json_esc(&m.id),
            json_esc(&m.sites),
            json_esc(&m.cfg_value),
            json_esc(&m.cfg_kind),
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
    });
    save_mods(mods);
}
