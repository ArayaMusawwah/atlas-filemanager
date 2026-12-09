//! Standalone "Open With — Other Application" GPUI window for Linux.

use atlas_core::fs::desktop_apps::{launch_desktop_app, list_system_apps, DesktopApp};
use gpui::prelude::*;
use gpui::{
    div, px, size, Bounds, Context, Entity, FocusHandle, Focusable, KeyDownEvent, MouseButton,
    MouseDownEvent, SharedString, Window, WindowBounds, WindowOptions,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{h_flex, v_flex, ActiveTheme, Root};
use std::path::PathBuf;

pub(crate) struct OpenWithWindow {
    files: Vec<PathBuf>,
    all_apps: Vec<DesktopApp>,
    filtered: Vec<usize>,
    selected: usize,
    input: Entity<InputState>,
    _input_sub: gpui::Subscription,
    focus_handle: FocusHandle,
}

impl Focusable for OpenWithWindow {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl OpenWithWindow {
    pub(crate) fn open(files: Vec<PathBuf>, cx: &mut gpui::App) {
        if files.is_empty() {
            return;
        }
        let bounds = Bounds::centered(None, size(px(380.0), px(520.0)), cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: true,
            is_movable: true,
            is_resizable: false,
            ..Default::default()
        };
        let _ = cx.open_window(opts, move |window, cx| {
            window.set_window_title("Open With — Other Application");
            let view = cx.new(|cx| Self::new(files.clone(), window, cx));
            cx.new(|cx| Root::new(view, window, cx))
        });
    }

    fn new(files: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut all_apps = list_system_apps();
        all_apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let filtered: Vec<usize> = (0..all_apps.len()).collect();
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search application..."));
        let input_focus = input.read(cx).focus_handle(cx);
        window.focus(&input_focus, cx);

        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                this.apply_filter(cx);
            }
        });

        Self {
            files,
            all_apps,
            filtered,
            selected: 0,
            input,
            _input_sub: sub,
            focus_handle: cx.focus_handle(),
        }
    }

    fn apply_filter(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).value().trim().to_lowercase();
        if query.is_empty() {
            self.filtered = (0..self.all_apps.len()).collect();
        } else {
            self.filtered = self
                .all_apps
                .iter()
                .enumerate()
                .filter(|(_, app)| {
                    app.name.to_lowercase().contains(&query)
                        || app.id.to_lowercase().contains(&query)
                })
                .map(|(idx, _)| idx)
                .collect();
        }
        self.selected = 0;
        cx.notify();
    }

    fn launch_selected(&self, window: &mut Window) {
        if let Some(&app_idx) = self.filtered.get(self.selected) {
            if let Some(app) = self.all_apps.get(app_idx) {
                let _ = launch_desktop_app(app, &self.files);
                window.remove_window();
            }
        }
    }

    fn handle_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "escape" => {
                cx.stop_propagation();
                window.remove_window();
            }
            "enter" => {
                cx.stop_propagation();
                self.launch_selected(window);
            }
            "down" => {
                if !self.filtered.is_empty() {
                    self.selected = (self.selected + 1).min(self.filtered.len() - 1);
                    cx.stop_propagation();
                    cx.notify();
                }
            }
            "up" => {
                if !self.filtered.is_empty() {
                    self.selected = self.selected.saturating_sub(1);
                    cx.stop_propagation();
                    cx.notify();
                }
            }
            _ => {}
        }
    }
}

impl Render for OpenWithWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let bg = t.background;
        let fg = t.foreground;
        let muted = t.muted_foreground;
        let border = t.border;
        let accent = t.accent;
        let accent_fg = t.accent_foreground;
        let hover = t.muted;

        let target_label = match self.files.as_slice() {
            [one] => one
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| one.display().to_string()),
            many => format!("{} items", many.len()),
        };

        v_flex()
            .size_full()
            .bg(bg)
            .text_color(fg)
            .p_3()
            .gap_2p5()
            .track_focus(&self.focus_handle)
            .capture_key_down(cx.listener(Self::handle_key_down))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(format!("Open \"{target_label}\" with...")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("{} apps", self.filtered.len())),
                    ),
            )
            .child(Input::new(&self.input))
            .child(
                div()
                    .id("open-with-app-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .border_1()
                    .border_color(border)
                    .rounded_md()
                    .p_1()
                    .children(self.filtered.iter().enumerate().take(200).map(|(row_i, &app_idx)| {
                        let app = &self.all_apps[app_idx];
                        let is_sel = row_i == self.selected;
                        let subtitle = app.id.clone();
                        h_flex()
                            .id(SharedString::from(format!("open-with-row-{row_i}")))
                            .w_full()
                            .px_2p5()
                            .py_1p5()
                            .rounded_sm()
                            .cursor_pointer()
                            .justify_between()
                            .items_center()
                            .when(is_sel, |s| s.bg(accent).text_color(accent_fg))
                            .when(!is_sel, |s| s.hover(move |s| s.bg(hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                                    this.selected = row_i;
                                    if ev.click_count >= 2 {
                                        this.launch_selected(window);
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .truncate()
                                    .child(app.name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if is_sel { accent_fg } else { muted })
                                    .truncate()
                                    .child(subtitle),
                            )
                    })),
            )
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        div()
                            .id("open-with-cancel")
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(border)
                            .cursor_pointer()
                            .text_sm()
                            .hover(move |s| s.bg(hover))
                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                window.remove_window();
                            })
                            .child("Cancel"),
                    )
                    .child(
                        div()
                            .id("open-with-launch")
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(accent)
                            .text_color(accent_fg)
                            .cursor_pointer()
                            .text_sm()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, _| {
                                    this.launch_selected(window);
                                }),
                            )
                            .child("Open"),
                    ),
            )
    }
}
