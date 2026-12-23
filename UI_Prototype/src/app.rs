use crate::components::code_editor::CodeEditor;
use crate::components::config_modal::ConfigModal;
use crate::components::logo::load_logo_texture;
use crate::components::resize_frame::WindowResizeHandles;
use crate::components::script_sidebar::ScriptSidebar;
use crate::components::tab_bar::BottomTabBar;
use crate::components::title_bar::TitleBar;
use crate::state::{AppAction, AppState};
use crate::theme::{configure_theme, Palette, ResponsiveMetrics};
use eframe::egui::{self, Frame, Margin, Stroke, TextureHandle};
use std::time::{Duration, Instant};

/// Root application component (`RippleApp`) orchestrating state, responsive metrics,
/// and child UI components in a unidirectional React-like flow.
pub struct RippleApp {
    state: AppState,
    logo_texture: Option<TextureHandle>,
    last_status_poll: Instant,
}

impl RippleApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_theme(&cc.egui_ctx);
        let logo_texture = load_logo_texture(&cc.egui_ctx);
        Self {
            state: AppState::default(),
            logo_texture,
            last_status_poll: Instant::now(),
        }
    }
}

impl eframe::App for RippleApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Pure black #000000 framebuffer clear
        [0.0, 0.0, 0.0, 1.0]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.state.save_all_scripts();
        self.state.save_config();
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_status_poll.elapsed() >= Duration::from_secs(1) {
            self.state.refresh_status();
            self.last_status_poll = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_secs(1));

        let metrics = ResponsiveMetrics::from_rect(ctx.screen_rect(), self.state.ui_scale);
        let mut pending_actions: Vec<AppAction> = Vec::new();

        // 1. Top Title Bar (Logo + Ripple v1.1 + Status Telemetry + Window Controls)
        let title_frame = Frame::new()
            .fill(Palette::PURE_BLACK)
            .inner_margin(Margin::ZERO);

        egui::TopBottomPanel::top("ripple_title_bar")
            .exact_height(metrics.titlebar_h)
            .frame(title_frame)
            .show_separator_line(false)
            .show(ctx, |ui| {
                if let Some(act) =
                    TitleBar::new(&self.state, self.logo_texture.as_ref(), metrics).show(ui)
                {
                    pending_actions.push(act);
                }
            });

        let workspace_top_pad = (6.0 * metrics.scale).clamp(2.0, 12.0) as i8;

        // 2. Bottom Bar (Monitored Script Tabs + Injector Icon)
        let bottom_bar_h = (36.0 * metrics.scale).clamp(28.0, 48.0);
        egui::TopBottomPanel::bottom("ripple_bottom_bar")
            .exact_height(bottom_bar_h)
            .frame(Frame::new().fill(Palette::PURE_BLACK).inner_margin(Margin::ZERO))
            .show_separator_line(false)
            .show(ctx, |ui| {
                if let Some(act) = BottomTabBar::new(
                    &self.state.scripts,
                    &self.state.monitored_tabs,
                    self.state.active_index,
                    self.state.status.is_attached,
                    metrics,
                )
                .show(ui)
                {
                    pending_actions.push(act);
                }
            });

        // 3. Right Script Collection Sidebar (inline on normal/wide windows; toggleable drawer when narrow)
        if metrics.show_sidebar_inline {
            let sidebar_frame = Frame::new()
                .fill(Palette::PURE_BLACK)
                .inner_margin(Margin {
                    left: 0,
                    right: metrics.outer_margin_right.round() as i8,
                    top: workspace_top_pad,
                    bottom: 0,
                });

            egui::SidePanel::right("ripple_script_sidebar")
                .exact_width(metrics.sidebar_w + metrics.outer_margin_right)
                .resizable(false)
                .frame(sidebar_frame)
                .show_separator_line(false)
                .show(ctx, |ui| {
                    if let Some(act) = ScriptSidebar::new(
                        &self.state.scripts,
                        self.state.active_index,
                        metrics,
                    )
                    .show(ui)
                    {
                        pending_actions.push(act);
                    }
                });
        }

        // 3. Central Code Editor Pane (flexible width & height)
        let editor_frame = Frame::new()
            .fill(Palette::PURE_BLACK)
            .inner_margin(Margin {
                left: 0,
                right: if metrics.show_sidebar_inline {
                    metrics.editor_sidebar_gap.round() as i8
                } else {
                    metrics.outer_margin_right.round() as i8
                },
                top: workspace_top_pad,
                bottom: 0,
            });

        egui::CentralPanel::default()
            .frame(editor_frame)
            .show(ctx, |ui| {
                let active_idx = self.state.active_index;
                let code_theme = self.state.active_code_theme();
                let is_renaming = self.state.renaming_script == Some(active_idx);
                // Ensure scripts is non-empty before splitting borrows
                let _ = self.state.active_script_mut();
                let script = &mut self.state.scripts[active_idx];
                if let Some(act) = CodeEditor::new(
                    script,
                    active_idx,
                    is_renaming,
                    &mut self.state.rename_buffer,
                    &mut self.state.rename_focus_requested,
                    code_theme,
                    metrics,
                )
                .show(ui)
                {
                    pending_actions.push(act);
                }
            });

        // 4. Compact Overlay Drawer for narrow viewports (< 620px width)
        if !metrics.show_sidebar_inline && self.state.mobile_sidebar_open {
            let screen = ctx.screen_rect();
            let drawer_w = (screen.width() * 0.68).clamp(220.0, 320.0);
            let drawer_rect = egui::Rect::from_min_max(
                egui::Pos2::new(screen.right() - drawer_w, screen.top() + metrics.titlebar_h),
                screen.max,
            );

            egui::Area::new(egui::Id::new("compact_sidebar_drawer"))
                .order(egui::Order::Middle)
                .fixed_pos(drawer_rect.min)
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(Palette::PURE_BLACK)
                        .stroke(Stroke::new(1.0, Palette::ROW_DIVIDER))
                        .inner_margin(Margin {
                            left: 8,
                            right: 12,
                            top: 8,
                            bottom: 8,
                        })
                        .show(ui, |ui| {
                            ui.set_min_size(drawer_rect.size() - egui::vec2(20.0, 16.0));
                            ui.set_max_size(drawer_rect.size() - egui::vec2(20.0, 16.0));
                            if let Some(act) = ScriptSidebar::new(
                                &self.state.scripts,
                                self.state.active_index,
                                metrics,
                            )
                            .show(ui)
                            {
                                pending_actions.push(act);
                            }
                        });
                });
        }

        // 5. Configuration modal (whole UI scale + 12 pure-black code themes)
        if self.state.config_open {
            let modal_actions = ConfigModal::new(
                self.state.ui_scale,
                self.state.code_theme_index,
                metrics,
            )
            .show(ctx);
            pending_actions.extend(modal_actions);
        }

        // 6. Frameless 8-way window resize handles
        WindowResizeHandles::show(ctx);

        // Apply all dispatched UI actions
        for action in pending_actions {
            self.state.dispatch(action);
        }
    }
}
