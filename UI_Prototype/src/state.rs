use crate::code_themes::{CodeTheme, CODE_THEMES};
use crate::config::UserConfig;
use std::fs;
use std::path::PathBuf;

/// Domain state and unidirectional UI actions (React/Elm-like state container).

#[derive(Debug, Clone)]
pub struct ScriptEntry {
    pub name: String,
    pub extension: String,
    pub content: String,
    pub path: Option<PathBuf>,
}

impl ScriptEntry {
    pub fn full_filename(&self) -> String {
        format!("{}.{}", self.name, self.extension)
    }
}

/// Resolves the jjsploit workspace directory (`%USERPROFILE%\Documents\jjsploit\workspace`).
pub fn workspace_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        PathBuf::from(profile)
            .join("Documents")
            .join("jjsploit")
            .join("workspace")
    } else {
        PathBuf::from("workspace")
    }
}

/// Loads `.lua`, `.luau`, and `.txt` script files from the workspace directory.
fn load_workspace_scripts(dir: &PathBuf) -> Vec<ScriptEntry> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut scripts = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !matches!(ext.as_str(), "lua" | "luau" | "txt") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let content = fs::read_to_string(&path).unwrap_or_default();
        scripts.push(ScriptEntry {
            name: stem.to_owned(),
            extension: ext,
            content,
            path: Some(path),
        });
    }

    scripts.sort_by(|a, b| {
        a.full_filename()
            .to_lowercase()
            .cmp(&b.full_filename().to_lowercase())
    });
    scripts
}

#[derive(Debug, Clone)]
pub struct RuntimeStatus {
    pub rbx_daemon: String,
    pub rbx_daemon_ok: bool,
    pub dll_latest: bool,
    pub is_attached: bool,
}

impl Default for RuntimeStatus {
    fn default() -> Self {
        Self {
            rbx_daemon: "not exist".to_owned(),
            rbx_daemon_ok: false,
            dll_latest: true,
            is_attached: false,
        }
    }
}

/// Actions dispatched upward from leaf UI components to the root `RippleApp`.
#[derive(Debug, Clone)]
pub enum AppAction {
    SelectScript(usize),
    ExecuteScript(usize),
    AddNewScript,
    MonitorScript(usize),
    CloseTab(usize),
    ClearScript(usize),
    RemoveScript(usize),
    StartRename(usize),
    CommitRename,
    CancelRename,
    ToggleAttach,
    ToggleDrawer,
    ToggleConfig,
    CloseConfig,
    SetUiScale(f32),
    SetCodeTheme(usize),
}

pub struct AppState {
    pub app_name: String,
    pub version: String,
    pub status: RuntimeStatus,
    pub workspace_path: PathBuf,
    pub scripts: Vec<ScriptEntry>,
    pub active_index: usize,
    /// Ordered list of script indices currently monitored in the bottom Tab bar.
    pub monitored_tabs: Vec<usize>,
    /// Inline filename rename state for the CodeEditor header.
    pub renaming_script: Option<usize>,
    pub rename_buffer: String,
    pub rename_focus_requested: bool,
    pub mobile_sidebar_open: bool,
    pub config_open: bool,
    pub ui_scale: f32,
    pub code_theme_index: usize,
    pub next_script_id: usize,
}

impl Default for AppState {
    fn default() -> Self {
        let saved = UserConfig::load();
        let workspace_path = workspace_dir();
        let mut scripts = load_workspace_scripts(&workspace_path);
        if scripts.is_empty() {
            let default_path = workspace_path.join("untitled.lua");
            scripts.push(ScriptEntry {
                name: "untitled".to_owned(),
                extension: "lua".to_owned(),
                content: String::new(),
                path: Some(default_path),
            });
        }
        let mut state = Self {
            app_name: "Ripple".to_owned(),
            version: "v1.1".to_owned(),
            status: RuntimeStatus::default(),
            workspace_path,
            scripts,
            active_index: 0,
            monitored_tabs: vec![0],
            renaming_script: None,
            rename_buffer: String::new(),
            rename_focus_requested: false,
            mobile_sidebar_open: false,
            config_open: false,
            ui_scale: saved.ui_scale,
            code_theme_index: saved.code_theme_index,
            next_script_id: 1,
        };
        state.refresh_status();
        state
    }
}

impl AppState {
    /// Poll real Roblox daemon and DLL attachment status from `clitype::dll_lib`.
    pub fn refresh_status(&mut self) {
        let rbx_running = clitype::dll_lib::is_roblox_running();
        let attached = clitype::dll_lib::is_attached();

        self.status.rbx_daemon_ok = rbx_running;
        self.status.rbx_daemon = if rbx_running {
            "running".to_owned()
        } else {
            "not exist".to_owned()
        };
        self.status.is_attached = attached;
    }

    pub fn save_config(&self) {
        UserConfig {
            ui_scale: self.ui_scale,
            code_theme_index: self.code_theme_index,
        }
        .save();
    }

    pub fn save_script(&self, idx: usize) {
        if let Some(script) = self.scripts.get(idx) {
            if let Some(path) = &script.path {
                if let Some(parent) = path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::write(path, &script.content);
            }
        }
    }

    pub fn save_all_scripts(&self) {
        for idx in 0..self.scripts.len() {
            self.save_script(idx);
        }
    }
    pub fn active_code_theme(&self) -> CodeTheme {
        CODE_THEMES
            .get(self.code_theme_index)
            .copied()
            .unwrap_or(CODE_THEMES[0])
    }

    pub fn active_script_mut(&mut self) -> &mut ScriptEntry {
        if self.scripts.is_empty() {
            self.scripts.push(ScriptEntry {
                name: "untitled".to_owned(),
                extension: "lua".to_owned(),
                content: String::new(),
                path: Some(self.workspace_path.join("untitled.lua")),
            });
            self.active_index = 0;
            self.monitored_tabs = vec![0];
        }
        if self.active_index >= self.scripts.len() {
            self.active_index = self.scripts.len() - 1;
        }
        &mut self.scripts[self.active_index]
    }

    pub fn dispatch(&mut self, action: AppAction) {
        match action {
            AppAction::SelectScript(idx) => {
                if idx < self.scripts.len() {
                    self.active_index = idx;
                    self.renaming_script = None;
                }
            }
            AppAction::ExecuteScript(idx) => {
                if let Some(script) = self.scripts.get(idx) {
                    self.active_index = idx;
                    self.save_script(idx);
                    let content = script.content.clone();
                    let _ = clitype::cli::execute_string(&content);
                }
            }
            AppAction::AddNewScript => {
                let mut name = format!("script_{}", self.next_script_id);
                self.next_script_id += 1;
                while self.workspace_path.join(format!("{}.lua", name)).exists() {
                    name = format!("script_{}", self.next_script_id);
                    self.next_script_id += 1;
                }
                let path = self.workspace_path.join(format!("{}.lua", name));
                let _ = fs::create_dir_all(&self.workspace_path);
                let _ = fs::write(&path, "");
                self.scripts.push(ScriptEntry {
                    name,
                    extension: "lua".to_owned(),
                    content: String::new(),
                    path: Some(path),
                });
                let new_idx = self.scripts.len() - 1;
                self.active_index = new_idx;
                if !self.monitored_tabs.contains(&new_idx) {
                    self.monitored_tabs.push(new_idx);
                }
            }
            AppAction::MonitorScript(idx) => {
                if idx < self.scripts.len() {
                    if !self.monitored_tabs.contains(&idx) {
                        self.monitored_tabs.push(idx);
                    }
                    self.active_index = idx;
                }
            }
            AppAction::CloseTab(tab_pos) => {
                if tab_pos < self.monitored_tabs.len() {
                    let removed_script = self.monitored_tabs.remove(tab_pos);
                    if self.active_index == removed_script && !self.monitored_tabs.is_empty() {
                        let fallback_pos = tab_pos.min(self.monitored_tabs.len() - 1);
                        self.active_index = self.monitored_tabs[fallback_pos];
                    }
                }
            }
            AppAction::ClearScript(idx) => {
                if let Some(script) = self.scripts.get_mut(idx) {
                    script.content.clear();
                }
                self.save_script(idx);
            }
            AppAction::RemoveScript(idx) => {
                if idx < self.scripts.len() {
                    self.scripts.remove(idx);

                    // Update monitored tab indices so they stay in sync after removal.
                    self.monitored_tabs.retain(|&i| i != idx);
                    for tab_idx in &mut self.monitored_tabs {
                        if *tab_idx > idx {
                            *tab_idx -= 1;
                        }
                    }

                    if self.scripts.is_empty() {
                        self.scripts.push(ScriptEntry {
                            name: "untitled".to_owned(),
                            extension: "lua".to_owned(),
                            content: String::new(),
                            path: Some(self.workspace_path.join("untitled.lua")),
                        });
                        self.active_index = 0;
                        self.monitored_tabs = vec![0];
                    } else if self.active_index >= self.scripts.len() {
                        self.active_index = self.scripts.len() - 1;
                    } else if idx < self.active_index {
                        self.active_index -= 1;
                    }
                }
            }
            AppAction::StartRename(idx) => {
                if let Some(script) = self.scripts.get(idx) {
                    self.renaming_script = Some(idx);
                    self.rename_buffer = script.full_filename();
                    self.rename_focus_requested = true;
                }
            }
            AppAction::CommitRename => {
                if let Some(idx) = self.renaming_script.take() {
                    let trimmed = self.rename_buffer.trim();
                    if !trimmed.is_empty() {
                        if let Some(script) = self.scripts.get_mut(idx) {
                            let old_path = script.path.clone();
                            if let Some((stem, ext)) = trimmed.rsplit_once('.') {
                                let stem = stem.trim();
                                let ext = ext.trim();
                                if !stem.is_empty() {
                                    script.name = stem.to_owned();
                                    if !ext.is_empty() {
                                        script.extension = ext.to_owned();
                                    }
                                }
                            } else {
                                script.name = trimmed.to_owned();
                            }
                            let new_path = self.workspace_path.join(script.full_filename());
                            if let Some(old) = old_path {
                                if old != new_path && old.exists() {
                                    let _ = fs::rename(&old, &new_path);
                                }
                            }
                            script.path = Some(new_path);
                        }
                    }
                }
                self.rename_focus_requested = false;
            }
            AppAction::CancelRename => {
                self.renaming_script = None;
                self.rename_focus_requested = false;
            }
            AppAction::ToggleAttach => {
                let _ = clitype::cli::attach_dll();
                self.refresh_status();
            }
            AppAction::ToggleDrawer => {
                self.mobile_sidebar_open = !self.mobile_sidebar_open;
            }
            AppAction::ToggleConfig => {
                self.config_open = !self.config_open;
            }
            AppAction::CloseConfig => {
                self.config_open = false;
            }
            AppAction::SetUiScale(scale) => {
                let clamped = scale.clamp(0.70, 1.45);
                if (self.ui_scale - clamped).abs() > f32::EPSILON {
                    self.ui_scale = clamped;
                    self.save_config();
                }
            }
            AppAction::SetCodeTheme(idx) => {
                if idx < CODE_THEMES.len() && self.code_theme_index != idx {
                    self.code_theme_index = idx;
                    self.save_config();
                }
            }
        }
    }
}
