// ============================================================================
// config.rs — Automatic Session & Preferences Persistence (JSON)
// ============================================================================

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

fn default_font_name() -> String {
    "Cascadia Code".to_string()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolbarStyle {
    #[default]
    IconsOnly,
    TextBesideIcons,
    TextUnderIcons,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme_idx: usize,
    pub font_size: i32,
    #[serde(default = "default_font_name")]
    pub font_name: String,
    #[serde(default)]
    pub font_path: Option<PathBuf>,
    #[serde(default)]
    pub toolbar_style: ToolbarStyle,
    #[serde(default)]
    pub show_menubar: bool,
    pub show_minimap: bool,
    pub show_sidebar: bool,
    pub show_whitespace: bool,
    pub show_indent_guides: bool,
    pub rainbow_brackets: bool,
    pub sticky_scroll: bool,
    pub inline_color_previews: bool,
    pub vim_enabled: bool,
    pub workspace_dir: Option<PathBuf>,
    pub open_files: Vec<PathBuf>,
    pub active_doc: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme_idx: 0,
            font_size: 15,
            font_name: default_font_name(),
            font_path: None,
            toolbar_style: ToolbarStyle::IconsOnly,
            show_menubar: false,
            show_minimap: true,
            show_sidebar: true,
            show_whitespace: false,
            show_indent_guides: true,
            rainbow_brackets: true,
            sticky_scroll: true,
            inline_color_previews: true,
            vim_enabled: false,
            workspace_dir: std::env::current_dir().ok(),
            open_files: Vec::new(),
            active_doc: 0,
        }
    }
}

impl AppConfig {
    fn config_base() -> PathBuf {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."))
    }

    fn config_path() -> PathBuf {
        Self::config_base()
            .join("gtk_code_editor")
            .join("session.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        // Seamless first-launch import from FLTK Studio Code Editor session
        let legacy = Self::config_base()
            .join("studio_code_editor")
            .join("session.json");
        if let Ok(raw) = fs::read_to_string(&legacy) {
            if let Ok(cfg) = serde_json::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &path);
            }
        }
    }
}
