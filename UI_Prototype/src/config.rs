use crate::code_themes::CODE_THEMES;
use std::fs;
use std::path::PathBuf;

/// Persistent user configuration saved automatically whenever settings change.
#[derive(Debug, Clone)]
pub struct UserConfig {
    pub ui_scale: f32,
    pub code_theme_index: usize,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            code_theme_index: 0,
        }
    }
}

impl UserConfig {
    /// Resolve the persistent config path (`%APPDATA%/Ripple/config.cfg` on Windows,
    /// falling back to `./ripple_config.cfg`).
    pub fn config_path() -> PathBuf {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let mut p = PathBuf::from(appdata);
            p.push("Ripple");
            p.push("config.cfg");
            return p;
        }
        if let Some(home) = std::env::var_os("HOME") {
            let mut p = PathBuf::from(home);
            p.push(".config");
            p.push("ripple");
            p.push("config.cfg");
            return p;
        }
        PathBuf::from("ripple_config.cfg")
    }

    pub fn load() -> Self {
        let mut cfg = Self::default();
        let path = Self::config_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return cfg;
        };

        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((key, val)) = line.split_once('=') {
                let key = key.trim();
                let val = val.trim();
                match key {
                    "ui_scale" => {
                        if let Ok(parsed) = val.parse::<f32>() {
                            if parsed.is_finite() {
                                cfg.ui_scale = parsed.clamp(0.70, 1.45);
                            }
                        }
                    }
                    "code_theme" => {
                        if let Some(idx) = CODE_THEMES.iter().position(|t| t.id == val) {
                            cfg.code_theme_index = idx;
                        }
                    }
                    _ => {}
                }
            }
        }

        cfg
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let theme_id = CODE_THEMES
            .get(self.code_theme_index)
            .map(|t| t.id)
            .unwrap_or(CODE_THEMES[0].id);

        let content = format!(
            "# Ripple UI Configuration\nui_scale={:.2}\ncode_theme={}\n",
            self.ui_scale.clamp(0.70, 1.45),
            theme_id
        );
        let _ = fs::write(path, content);
    }
}
