//! Confirmation modal for permanent file deletion (`Shift+Delete` / `Delete Permanently`).

use crate::app::App;
use gpui::prelude::*;
use gpui::ColorExt as _;
use gpui::{div, px, AnyElement, Context, KeyDownEvent, MouseButton};
use gpui_component::{h_flex, v_flex, ActiveTheme, StyledExt as _};

impl App {
    pub(crate) fn render_permanent_delete_confirm(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(paths) = self.pending_permanent_delete.as_ref() else {
            return div().into_any_element();
        };
        let (popover, fg, muted, border, danger, danger_fg, hover_bg) = {
            let t = cx.theme();
            (
                t.popover,
                t.popover_foreground,
                t.muted_foreground,
                t.border,
                t.danger,
                t.danger_foreground,
                t.list_hover,
            )
        };
        let count = paths.len();
        let preview_names: Vec<String> = paths
            .iter()
            .take(5)
            .map(|p| {
                p.file_name()
                    .map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
            })
            .collect();
        let extra = count.saturating_sub(preview_names.len());
        let heading = if count == 1 {
            "Delete 1 item permanently?".to_string()
        } else {
            format!("Delete {count} items permanently?")
        };

        let view = cx.entity();
        let focus = self.overlay_focus(cx);

        let mut list = v_flex()
            .w_full()
            .gap_1()
            .px_3()
            .py_2()
            .rounded_md()
            .bg(hover_bg.opacity(0.45))
            .border_1()
            .border_color(border.opacity(0.7));
        for name in preview_names {
            list = list.child(div().text_xs().text_color(fg).truncate().child(name));
        }
        if extra > 0 {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(format!("... and {extra} more")),
            );
        }

        let cancel_view = view.clone();
        let confirm_view = view.clone();
        let key_view = view.clone();
        let scrim_view = view;

        let panel = v_flex()
            .id("perm-delete-panel")
            .w(px(420.0))
            .p_5()
            .gap_4()
            .rounded_xl()
            .bg(popover)
            .text_color(fg)
            .border_1()
            .border_color(border)
            .shadow_xl()
            .track_focus(&focus)
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .on_key_down(move |ev: &KeyDownEvent, _w, cx| {
                match ev.keystroke.key.as_str() {
                    "escape" => {
                        cx.stop_propagation();
                        key_view.update(cx, |this, cx| {
                            this.pending_permanent_delete = None;
                            cx.notify();
                        });
                    }
                    "enter" => {
                        cx.stop_propagation();
                        key_view.update(cx, |this, cx| {
                            if let Some(paths) = this.pending_permanent_delete.take() {
                                this.delete_files(paths, false);
                            }
                            cx.notify();
                        });
                    }
                    _ => {}
                }
            })
            .child(
                v_flex()
                    .gap_1p5()
                    .child(div().text_base().font_semibold().child(heading))
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("These items will be permanently removed and cannot be recovered from Trash."),
                    ),
            )
            .child(list)
            .child(
                h_flex()
                    .w_full()
                    .justify_end()
                    .gap_2()
                    .child(
                        div()
                            .id("perm-delete-cancel")
                            .px_3()
                            .py_1p5()
                            .rounded_md()
                            .cursor_pointer()
                            .border_1()
                            .border_color(border)
                            .text_sm()
                            .hover(move |h| h.bg(hover_bg))
                            .on_click(move |_, _, cx| {
                                cancel_view.update(cx, |this, cx| {
                                    this.pending_permanent_delete = None;
                                    cx.notify();
                                });
                            })
                            .child("Cancel"),
                    )
                    .child(
                        div()
                            .id("perm-delete-confirm")
                            .px_3()
                            .py_1p5()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(danger)
                            .text_color(danger_fg)
                            .text_sm()
                            .font_semibold()
                            .on_click(move |_, _, cx| {
                                confirm_view.update(cx, |this, cx| {
                                    if let Some(paths) = this.pending_permanent_delete.take() {
                                        this.delete_files(paths, false);
                                    }
                                    cx.notify();
                                });
                            })
                            .child("Delete Permanently"),
                    ),
            )
            .into_any_element();

        self.overlay_scrim_custom(
            "scrim-perm-delete",
            scrim_view,
            |this| {
                this.pending_permanent_delete = None;
            },
            focus,
            panel,
            cx,
        )
    }
}
