//! Notification center popover anchored to the top-right bell button.

use crate::app::App;
use crate::ui::icons::{icon, AtlasIcon};
use atlas_model::overlay::ToastKind;
use gpui::prelude::*;
use gpui::ColorExt as _;
use gpui::{deferred, div, px, AnyElement, Context, MouseButton};
use gpui_component::{h_flex, v_flex, ActiveTheme, StyledExt as _};

impl App {
    pub(crate) fn render_notification_center(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (popover, fg, muted, border, primary, danger, hover_bg) = {
            let t = cx.theme();
            (
                t.popover,
                t.popover_foreground,
                t.muted_foreground,
                t.border,
                t.primary,
                t.danger,
                t.list_hover,
            )
        };
        let view = cx.entity();
        let count = self.notifications.len();

        let header = h_flex()
            .w_full()
            .items_center()
            .justify_between()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(border)
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(icon(AtlasIcon::Bell, 14.0, fg))
                    .child(div().text_sm().font_semibold().child("Notifications"))
                    .when(count > 0, |s| {
                        s.child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded_full()
                                .bg(border)
                                .text_xs()
                                .text_color(muted)
                                .child(count.to_string()),
                        )
                    }),
            )
            .when(count > 0, |s| {
                let view = view.clone();
                s.child(
                    div()
                        .id("notif-clear-all")
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .cursor_pointer()
                        .text_xs()
                        .text_color(muted)
                        .hover(move |h| h.bg(hover_bg).text_color(fg))
                        .on_click(move |_, _, cx| {
                            view.update(cx, |this, cx| {
                                this.notifications.clear();
                                this.unread_notifications = 0;
                                cx.notify();
                            });
                        })
                        .child("Clear all"),
                )
            });

        let mut list = v_flex().id("notif-list").w_full().max_h(px(380.0)).overflow_y_scroll();
        if self.notifications.is_empty() {
            list = list.child(
                div()
                    .w_full()
                    .py_8()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(muted)
                    .child("No notifications yet"),
            );
        } else {
            for (idx, entry) in self.notifications.iter().rev().enumerate() {
                let dot_color = match entry.kind {
                    ToastKind::Error => danger,
                    ToastKind::Info => primary,
                };
                list = list.child(
                    h_flex()
                        .id(("notif-item", idx))
                        .w_full()
                        .items_start()
                        .gap_2p5()
                        .px_4()
                        .py_2p5()
                        .when(idx > 0, |s| s.border_t_1().border_color(border.opacity(0.5)))
                        .child(
                            div()
                                .mt(px(6.0))
                                .size(px(7.0))
                                .flex_none()
                                .rounded_full()
                                .bg(dot_color),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(fg)
                                        .child(entry.message.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(entry.timestamp.clone()),
                                ),
                        ),
                );
            }
        }

        let panel = v_flex()
            .id("notif-panel")
            .absolute()
            .top(px(50.0))
            .right(px(16.0))
            .w(px(360.0))
            .rounded_xl()
            .bg(popover)
            .text_color(fg)
            .border_1()
            .border_color(border)
            .shadow_xl()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .child(header)
            .child(list);

        let backdrop = div()
            .id("scrim-notifications")
            .absolute()
            .inset_0()
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                view.update(cx, |this, cx| {
                    this.show_notifications = false;
                    cx.notify();
                });
            })
            .child(panel);

        deferred(backdrop).into_any_element()
    }
}
