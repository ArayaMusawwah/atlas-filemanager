//! Native in-app "Extract To" destination folder picker modal (replaces system portal).

use crate::app::fs_sync::ArchiveExtractMode;
use crate::app::App;
use crate::ui::icons::{icon, AtlasIcon};
use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, Context, Entity, FocusHandle, Focusable, KeyDownEvent, MouseButton,
    SharedString, Window,
};
use gpui_component::input::InputState;
use gpui_component::{h_flex, v_flex, ActiveTheme};
use std::path::{Path, PathBuf};

pub(crate) fn list_subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .filter_map(|e| {
            let ft = e.file_type().ok()?;
            if ft.is_dir() {
                let name = e.file_name();
                if !name.to_string_lossy().starts_with('.') {
                    return Some(e.path());
                }
            }
            None
        })
        .collect();
    dirs.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .cmp(
                &b.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase(),
            )
    });
    dirs
}

impl App {
    pub(crate) fn extract_pick_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let seed = self
            .extract_pick
            .as_ref()
            .map(|s| s.current_dir.display().to_string())
            .unwrap_or_default();
        self.extract_pick_input
            .get_or_insert_with(|| {
                crate::ui::text_input::single_line(window, cx, "/path/to/destination", seed)
            })
            .clone()
    }

    pub(crate) fn extract_pick_focus(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> FocusHandle {
        self.extract_pick_input(window, cx)
            .read(cx)
            .focus_handle(cx)
    }

    fn close_extract_pick(&mut self) {
        self.extract_pick = None;
        self.extract_pick_input = None;
    }

    fn set_extract_dir(&mut self, dir: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if !dir.is_dir() {
            return;
        }
        let subdirs = list_subdirs(&dir);
        let text = dir.display().to_string();
        if let Some(state) = self.extract_pick.as_mut() {
            state.current_dir = dir;
            state.subdirs = subdirs;
        }
        if let Some(input) = self.extract_pick_input.clone() {
            input.update(cx, |st, cx| st.set_value(text, window, cx));
        }
    }

    fn submit_extract_pick(&mut self, cx: &mut Context<Self>) {
        let typed = self
            .extract_pick_input
            .as_ref()
            .map(|i| i.read(cx).value().trim().to_string())
            .unwrap_or_default();
        let Some(state) = self.extract_pick.take() else {
            return;
        };
        self.extract_pick_input = None;
        let dest = if typed.is_empty() {
            state.current_dir
        } else {
            PathBuf::from(typed)
        };
        if let Err(err) = std::fs::create_dir_all(&dest) {
            self.toast_error(format!("Cannot create destination {}: {err}", dest.display()));
            return;
        }
        self.extract_archives(state.archives, ArchiveExtractMode::Directory(dest));
    }

    pub(crate) fn render_extract_pick(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(state) = self.extract_pick.as_ref() else {
            return div().into_any_element();
        };
        let (popover, fg, muted, border, accent, accent_fg, hover_bg) = {
            let t = cx.theme();
            (
                t.popover,
                t.popover_foreground,
                t.muted_foreground,
                t.border,
                t.accent,
                t.accent_foreground,
                t.list_hover,
            )
        };
        let archive_label = if state.archives.len() == 1 {
            state.archives[0]
                .file_name()
                .map_or_else(|| "1 archive".to_string(), |n| n.to_string_lossy().into_owned())
        } else {
            format!("{} archives", state.archives.len())
        };
        let parent_dir = state.current_dir.parent().map(Path::to_path_buf);
        let subdirs = state.subdirs.clone();

        let view = cx.entity();
        let focus = self.overlay_focus(cx);
        let input = self.extract_pick_input(window, cx);

        let up_view = view.clone();
        let home_view = view.clone();
        let cancel_view = view.clone();
        let ok_view = view.clone();

        let mut dir_list = v_flex()
            .id("extract-dir-list")
            .w_full()
            .h(px(210.0))
            .overflow_y_scroll()
            .rounded_md()
            .border_1()
            .border_color(border)
            .p_1()
            .gap_0p5();

        if subdirs.is_empty() {
            dir_list = dir_list.child(
                div()
                    .w_full()
                    .py_6()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(muted)
                    .child("No subfolders"),
            );
        } else {
            for (idx, subdir) in subdirs.into_iter().enumerate() {
                let name = subdir
                    .file_name()
                    .map_or_else(|| subdir.display().to_string(), |n| n.to_string_lossy().into_owned());
                let row_view = view.clone();
                dir_list = dir_list.child(
                    h_flex()
                        .id(SharedString::from(format!("extract-sub-{idx}")))
                        .w_full()
                        .px_2()
                        .py_1()
                        .gap_2()
                        .items_center()
                        .rounded_sm()
                        .cursor_pointer()
                        .hover(move |h| h.bg(hover_bg))
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            let dir = subdir.clone();
                            row_view.update(cx, |this, cx| {
                                this.set_extract_dir(dir, window, cx);
                                cx.notify();
                            });
                        })
                        .child(icon(AtlasIcon::Folder, 14.0, accent))
                        .child(div().text_xs().text_color(fg).truncate().child(name)),
                );
            }
        }

        let panel = v_flex()
            .id("extract-pick-panel")
            .w(px(460.0))
            .bg(popover)
            .text_color(fg)
            .border_1()
            .border_color(border)
            .rounded_xl()
            .shadow_xl()
            .occlude()
            .p_4()
            .gap_3()
            .track_focus(&focus)
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, _w, cx| {
                match ev.keystroke.key.as_str() {
                    "escape" => {
                        this.close_extract_pick();
                        cx.stop_propagation();
                        cx.notify();
                    }
                    "enter" => {
                        this.submit_extract_pick(cx);
                        cx.stop_propagation();
                        cx.notify();
                    }
                    _ => {}
                }
            }))
            .child(
                v_flex()
                    .gap_0p5()
                    .child(
                        div()
                            .text_base()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("Extract To"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("Source: {archive_label}")),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap_1p5()
                    .items_center()
                    .child(
                        div()
                            .id("extract-up-btn")
                            .px_2()
                            .py_1p5()
                            .rounded_md()
                            .border_1()
                            .border_color(border)
                            .cursor_pointer()
                            .when(parent_dir.is_none(), |s| s.opacity(0.4))
                            .hover(move |h| h.bg(hover_bg))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                if let Some(p) = parent_dir.clone() {
                                    up_view.update(cx, |this, cx| {
                                        this.set_extract_dir(p, window, cx);
                                        cx.notify();
                                    });
                                }
                            })
                            .child(icon(AtlasIcon::ArrowUp, 13.0, fg)),
                    )
                    .child(
                        div()
                            .id("extract-home-btn")
                            .px_2()
                            .py_1p5()
                            .rounded_md()
                            .border_1()
                            .border_color(border)
                            .cursor_pointer()
                            .hover(move |h| h.bg(hover_bg))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                if let Some(home) = dirs::home_dir() {
                                    home_view.update(cx, |this, cx| {
                                        this.set_extract_dir(home, window, cx);
                                        cx.notify();
                                    });
                                }
                            })
                            .child(icon(AtlasIcon::House, 13.0, fg)),
                    )
                    .child(div().flex_1().child(crate::ui::text_input::bordered(&input))),
            )
            .child(dir_list)
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        div()
                            .id("extract-pick-cancel")
                            .px_3()
                            .py_1p5()
                            .rounded_md()
                            .border_1()
                            .border_color(border)
                            .cursor_pointer()
                            .text_sm()
                            .hover(move |h| h.bg(hover_bg))
                            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                cancel_view.update(cx, |this, cx| {
                                    this.close_extract_pick();
                                    cx.notify();
                                });
                            })
                            .child("Cancel"),
                    )
                    .child(
                        div()
                            .id("extract-pick-ok")
                            .px_3()
                            .py_1p5()
                            .rounded_md()
                            .bg(accent)
                            .text_color(accent_fg)
                            .cursor_pointer()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                ok_view.update(cx, |this, cx| {
                                    this.submit_extract_pick(cx);
                                    cx.notify();
                                });
                            })
                            .child("Extract"),
                    ),
            )
            .into_any_element();

        self.overlay_scrim_custom(
            "scrim-extract-to",
            view,
            |this| this.close_extract_pick(),
            focus,
            panel,
            cx,
        )
    }
}
