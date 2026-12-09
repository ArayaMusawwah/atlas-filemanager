//! Dolphin-style "Compress to Archive" dialog window.

use gpui::prelude::*;
use gpui::{
    div, px, size, Bounds, Context, Entity, FocusHandle, Focusable, KeyDownEvent, MouseButton,
    SharedString, Window, WindowBounds, WindowOptions,
};
use gpui_component::input::{Input, InputState};
use gpui_component::{h_flex, v_flex, ActiveTheme, Root};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArchiveFormat {
    Zip,
    SevenZ,
    TarGz,
    TarZst,
    TarXz,
    TarBz2,
    TarLz4,
    Tar,
}

impl ArchiveFormat {
    const ALL: [Self; 8] = [
        Self::Zip,
        Self::SevenZ,
        Self::TarGz,
        Self::TarZst,
        Self::TarXz,
        Self::TarBz2,
        Self::TarLz4,
        Self::Tar,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Zip => "Zip archive (.zip) — Universal",
            Self::SevenZ => "7-Zip archive (.7z) — High ratio",
            Self::TarGz => "Tar + Gzip (.tar.gz) — Reliable",
            Self::TarZst => "Tar + Zstd (.tar.zst) — Fast",
            Self::TarXz => "Tar + XZ (.tar.xz) — Max ratio",
            Self::TarBz2 => "Tar + Bzip2 (.tar.bz2) — Classic",
            Self::TarLz4 => "Tar + LZ4 (.tar.lz4) — Ultra fast",
            Self::Tar => "Tar archive (.tar) — Uncompressed",
        }
    }

    const fn ext(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::SevenZ => "7z",
            Self::TarGz => "tar.gz",
            Self::TarZst => "tar.zst",
            Self::TarXz => "tar.xz",
            Self::TarBz2 => "tar.bz2",
            Self::TarLz4 => "tar.lz4",
            Self::Tar => "tar",
        }
    }

    const fn supports_password(self) -> bool {
        matches!(self, Self::Zip | Self::SevenZ)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CompressionMethod {
    Default,
    Store,
    Deflate,
    BZip2,
    Lzma,
    Lzma2,
}

impl CompressionMethod {
    const ALL: [Self; 6] = [
        Self::Default,
        Self::Store,
        Self::Deflate,
        Self::BZip2,
        Self::Lzma,
        Self::Lzma2,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Store => "Store (No compression)",
            Self::Deflate => "Deflate",
            Self::BZip2 => "BZip2",
            Self::Lzma => "LZMA",
            Self::Lzma2 => "LZMA2",
        }
    }

    const fn available_for(format: ArchiveFormat) -> &'static [Self] {
        match format {
            ArchiveFormat::Zip => &[Self::Default, Self::Store, Self::Deflate, Self::BZip2, Self::Lzma],
            ArchiveFormat::SevenZ => &[Self::Default, Self::Store, Self::Lzma2, Self::Lzma, Self::BZip2],
            ArchiveFormat::Tar => &[Self::Store],
            _ => &[Self::Default],
        }
    }
}

pub(crate) struct CompressWindow {
    sources: Vec<PathBuf>,
    folder_input: Entity<InputState>,
    name_input: Entity<InputState>,
    password_input: Entity<InputState>,
    verify_input: Entity<InputState>,
    format: ArchiveFormat,
    method: CompressionMethod,
    level: u8,
    show_type_menu: bool,
    show_method_menu: bool,
    on_done: flume::Sender<Result<String, String>>,
    error_msg: Option<String>,
    focus_handle: FocusHandle,
}

impl Focusable for CompressWindow {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl CompressWindow {
    pub(crate) fn open(
        sources: Vec<PathBuf>,
        on_done: flume::Sender<Result<String, String>>,
        cx: &mut gpui::App,
    ) {
        if sources.is_empty() {
            return;
        }
        let bounds = Bounds::centered(None, size(px(420.0), px(580.0)), cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: true,
            is_movable: true,
            is_resizable: false,
            ..Default::default()
        };
        let _ = cx.open_window(opts, move |window, cx| {
            window.set_window_title("Compress to Archive");
            let view = cx.new(|cx| Self::new(sources.clone(), on_done.clone(), window, cx));
            cx.new(|cx| Root::new(view, window, cx))
        });
    }

    fn new(
        sources: Vec<PathBuf>,
        on_done: flume::Sender<Result<String, String>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let default_dir = sources
            .first()
            .and_then(|p| p.parent())
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "/tmp".to_string());
        let default_name = sources
            .first()
            .and_then(|p| p.file_stem().or_else(|| p.file_name()))
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "archive".to_string());

        let folder_input = cx.new(|cx| {
            let mut st = InputState::new(window, cx);
            st.set_value(default_dir, window, cx);
            st
        });
        let name_input = cx.new(|cx| {
            let mut st = InputState::new(window, cx);
            st.set_value(default_name, window, cx);
            st
        });
        let password_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Optional password")
                .masked(true)
        });
        let verify_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Verify password")
                .masked(true)
        });

        let name_focus = name_input.read(cx).focus_handle(cx);
        window.focus(&name_focus, cx);

        Self {
            sources,
            folder_input,
            name_input,
            password_input,
            verify_input,
            format: ArchiveFormat::Zip,
            method: CompressionMethod::Default,
            level: 5,
            show_type_menu: false,
            show_method_menu: false,
            on_done,
            error_msg: None,
            focus_handle: cx.focus_handle(),
        }
    }

    fn set_format(&mut self, fmt: ArchiveFormat) {
        self.format = fmt;
        let allowed = CompressionMethod::available_for(fmt);
        if !allowed.contains(&self.method) {
            self.method = allowed[0];
        }
        self.show_type_menu = false;
        self.error_msg = None;
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dir_str = self.folder_input.read(cx).value().trim().to_string();
        let name_str = self.name_input.read(cx).value().trim().to_string();
        let pass = self.password_input.read(cx).value().to_string();
        let verify = self.verify_input.read(cx).value().to_string();

        if dir_str.is_empty() || name_str.is_empty() {
            self.error_msg = Some("Folder and filename are required".to_string());
            cx.notify();
            return;
        }
        if !pass.is_empty() && pass != verify {
            self.error_msg = Some("Passwords do not match".to_string());
            cx.notify();
            return;
        }
        if !pass.is_empty() && !self.format.supports_password() {
            self.error_msg =
                Some("Password protection is only supported for .zip and .7z".to_string());
            cx.notify();
            return;
        }

        let dest_dir = PathBuf::from(&dir_str);
        let ext = self.format.ext();
        let filename = if name_str.ends_with(&format!(".{ext}")) {
            name_str
        } else {
            format!("{name_str}.{ext}")
        };
        let out_path = dest_dir.join(&filename);
        let sources = self.sources.clone();
        let format = self.format;
        let method = self.method;
        let level = self.level;
        let on_done = self.on_done.clone();

        std::thread::spawn(move || {
            let Some(first_parent) = sources.first().and_then(|p| p.parent()).map(PathBuf::from)
            else {
                let _ = on_done.send(Err("Invalid source path".to_string()));
                return;
            };
            let res = run_archive_cmd(format, method, level, &pass, &out_path, &first_parent, &sources);
            match res {
                Ok(out) if out.status.success() => {
                    let _ = on_done.send(Ok(format!("Created {filename}")));
                }
                Ok(out) => {
                    let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    let _ = on_done.send(Err(if msg.is_empty() {
                        format!("Compression exited with {}", out.status)
                    } else {
                        msg
                    }));
                }
                Err(err) => {
                    let _ = on_done.send(Err(format!("Failed to compress: {err}")));
                }
            }
        });

        window.remove_window();
    }

    fn handle_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "escape" => {
                cx.stop_propagation();
                if self.show_type_menu || self.show_method_menu {
                    self.show_type_menu = false;
                    self.show_method_menu = false;
                    cx.notify();
                } else {
                    window.remove_window();
                }
            }
            "enter" => {
                cx.stop_propagation();
                self.submit(window, cx);
            }
            _ => {}
        }
    }
}

fn run_archive_cmd(
    format: ArchiveFormat,
    method: CompressionMethod,
    level: u8,
    pass: &str,
    out_path: &PathBuf,
    first_parent: &PathBuf,
    sources: &[PathBuf],
) -> std::io::Result<std::process::Output> {
    let add_sources = |cmd: &mut std::process::Command| {
        for s in sources {
            let rel = s.file_name().unwrap_or_else(|| s.as_os_str());
            cmd.arg(rel);
        }
    };

    match format {
        ArchiveFormat::Tar => {
            let mut cmd = std::process::Command::new("tar");
            cmd.arg("-cf").arg(out_path).arg("-C").arg(first_parent);
            add_sources(&mut cmd);
            cmd.output()
        }
        ArchiveFormat::TarGz => {
            let mut cmd = std::process::Command::new("tar");
            cmd.env("GZIP", format!("-{}", level.max(1)))
                .arg("-czf")
                .arg(out_path)
                .arg("-C")
                .arg(first_parent);
            add_sources(&mut cmd);
            cmd.output()
        }
        ArchiveFormat::TarBz2 => {
            let mut cmd = std::process::Command::new("tar");
            cmd.env("BZIP2", format!("-{}", level.max(1)))
                .arg("-cjf")
                .arg(out_path)
                .arg("-C")
                .arg(first_parent);
            add_sources(&mut cmd);
            cmd.output()
        }
        ArchiveFormat::TarXz => {
            let mut cmd = std::process::Command::new("tar");
            cmd.env("XZ_OPT", format!("-{}", level.min(9)))
                .arg("-cJf")
                .arg(out_path)
                .arg("-C")
                .arg(first_parent);
            add_sources(&mut cmd);
            cmd.output()
        }
        ArchiveFormat::TarZst => {
            let mut cmd = std::process::Command::new("tar");
            cmd.env("ZSTD_CLEVEL", format!("{}", level.max(1)))
                .arg("--zstd")
                .arg("-cf")
                .arg(out_path)
                .arg("-C")
                .arg(first_parent);
            add_sources(&mut cmd);
            cmd.output()
        }
        ArchiveFormat::TarLz4 => {
            let mut cmd = std::process::Command::new("tar");
            cmd.arg("--use-compress-program=lz4")
                .arg("-cf")
                .arg(out_path)
                .arg("-C")
                .arg(first_parent);
            add_sources(&mut cmd);
            cmd.output()
        }
        ArchiveFormat::Zip | ArchiveFormat::SevenZ => {
            let use_karc_store =
                pass.is_empty() && (method == CompressionMethod::Store || level == 0);
            let use_karc_default =
                pass.is_empty() && method == CompressionMethod::Default && level == 5;

            if use_karc_store {
                let mut cmd = std::process::Command::new("karc");
                cmd.current_dir(first_parent).arg("a").arg("-0").arg(out_path);
                add_sources(&mut cmd);
                cmd.output()
            } else if use_karc_default {
                let mut cmd = std::process::Command::new("karc");
                cmd.current_dir(first_parent).arg("a").arg(out_path);
                add_sources(&mut cmd);
                cmd.output()
            } else {
                let mut cmd = std::process::Command::new("7z");
                cmd.current_dir(first_parent)
                    .arg("a")
                    .arg(if format == ArchiveFormat::Zip {
                        "-tzip"
                    } else {
                        "-t7z"
                    })
                    .arg(format!("-mx={level}"));
                match (format, method) {
                    (ArchiveFormat::Zip, CompressionMethod::Store) => {
                        cmd.arg("-mm=Copy");
                    }
                    (ArchiveFormat::Zip, CompressionMethod::Deflate) => {
                        cmd.arg("-mm=Deflate");
                    }
                    (ArchiveFormat::Zip, CompressionMethod::BZip2) => {
                        cmd.arg("-mm=BZip2");
                    }
                    (ArchiveFormat::Zip, CompressionMethod::Lzma) => {
                        cmd.arg("-mm=LZMA");
                    }
                    (ArchiveFormat::SevenZ, CompressionMethod::Store) => {
                        cmd.arg("-m0=Copy");
                    }
                    (ArchiveFormat::SevenZ, CompressionMethod::Lzma2) => {
                        cmd.arg("-m0=LZMA2");
                    }
                    (ArchiveFormat::SevenZ, CompressionMethod::Lzma) => {
                        cmd.arg("-m0=LZMA");
                    }
                    (ArchiveFormat::SevenZ, CompressionMethod::BZip2) => {
                        cmd.arg("-m0=BZip2");
                    }
                    _ => {}
                }
                if !pass.is_empty() {
                    cmd.arg(format!("-p{pass}"));
                    if format == ArchiveFormat::Zip {
                        cmd.arg("-mem=AES256");
                    } else {
                        cmd.arg("-mhe=on");
                    }
                }
                cmd.arg(out_path);
                add_sources(&mut cmd);
                cmd.output()
            }
        }
    }
}

impl Render for CompressWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let bg = t.background;
        let popover = t.popover;
        let fg = t.foreground;
        let muted = t.muted_foreground;
        let border = t.border;
        let accent = t.accent;
        let accent_fg = t.accent_foreground;
        let hover = t.muted;

        let methods = CompressionMethod::available_for(self.format);

        v_flex()
            .size_full()
            .relative()
            .bg(bg)
            .text_color(fg)
            .p_4()
            .gap_3()
            .track_focus(&self.focus_handle)
            .capture_key_down(cx.listener(Self::handle_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.show_type_menu || this.show_method_menu {
                        this.show_type_menu = false;
                        this.show_method_menu = false;
                        cx.notify();
                    }
                }),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(div().text_xs().text_color(muted).child("Folder:"))
                    .child(Input::new(&self.folder_input)),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(div().text_xs().text_color(muted).child("Filename:"))
                    .child(Input::new(&self.name_input)),
            )
            .child(
                v_flex()
                    .relative()
                    .gap_1()
                    .child(div().text_xs().text_color(muted).child("Type:"))
                    .child(
                        h_flex()
                            .id("cmp-type-btn")
                            .w_full()
                            .justify_between()
                            .items_center()
                            .px_3()
                            .py_1p5()
                            .rounded_md()
                            .border_1()
                            .border_color(if self.show_type_menu { accent } else { border })
                            .bg(popover)
                            .cursor_pointer()
                            .text_xs()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.show_type_menu = !this.show_type_menu;
                                    this.show_method_menu = false;
                                    cx.notify();
                                }),
                            )
                            .child(self.format.label())
                            .child(div().text_color(muted).child("▾")),
                    )
                    .when(self.show_type_menu, |s| {
                        s.child(
                            v_flex()
                                .id("cmp-type-menu")
                                .mt_1()
                                .w_full()
                                .max_h(px(210.0))
                                .overflow_y_scroll()
                                .rounded_md()
                                .bg(popover)
                                .border_1()
                                .border_color(border)
                                .shadow_lg()
                                .children(ArchiveFormat::ALL.iter().map(|&fmt| {
                                    let active = self.format == fmt;
                                    div()
                                        .id(SharedString::from(format!("cmp-fmt-{}", fmt.ext())))
                                        .px_3()
                                        .py_1p5()
                                        .cursor_pointer()
                                        .text_xs()
                                        .when(active, |r| r.bg(accent).text_color(accent_fg))
                                        .when(!active, |r| r.hover(move |h| h.bg(hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.set_format(fmt);
                                                cx.notify();
                                            }),
                                        )
                                        .child(fmt.label())
                                })),
                        )
                    }),
            )
            .child(
                v_flex()
                    .relative()
                    .gap_1()
                    .child(div().text_xs().text_color(muted).child("Compression Method:"))
                    .child(
                        h_flex()
                            .id("cmp-method-btn")
                            .w_full()
                            .justify_between()
                            .items_center()
                            .px_3()
                            .py_1p5()
                            .rounded_md()
                            .border_1()
                            .border_color(if self.show_method_menu { accent } else { border })
                            .bg(popover)
                            .cursor_pointer()
                            .text_xs()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.show_method_menu = !this.show_method_menu;
                                    this.show_type_menu = false;
                                    cx.notify();
                                }),
                            )
                            .child(self.method.label())
                            .child(div().text_color(muted).child("▾")),
                    )
                    .when(self.show_method_menu, |s| {
                        s.child(
                            v_flex()
                                .id("cmp-method-menu")
                                .mt_1()
                                .w_full()
                                .rounded_md()
                                .bg(popover)
                                .border_1()
                                .border_color(border)
                                .shadow_lg()
                                .children(methods.iter().map(|&m| {
                                    let active = self.method == m;
                                    div()
                                        .id(SharedString::from(format!("cmp-m-{}", m.label())))
                                        .px_3()
                                        .py_1p5()
                                        .cursor_pointer()
                                        .text_xs()
                                        .when(active, |r| r.bg(accent).text_color(accent_fg))
                                        .when(!active, |r| r.hover(move |h| h.bg(hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.method = m;
                                                this.show_method_menu = false;
                                                cx.notify();
                                            }),
                                        )
                                        .child(m.label())
                                })),
                        )
                    }),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("Compression Level: {} (0 = Store, 9 = Max)", self.level)),
                    )
                    .child(h_flex().gap_1().children([0_u8, 1, 3, 5, 7, 9].into_iter().map(|lvl| {
                        let active = self.level == lvl;
                        div()
                            .id(SharedString::from(format!("cmp-lvl-{lvl}")))
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .border_1()
                            .border_color(if active { accent } else { border })
                            .when(active, |s| s.bg(accent).text_color(accent_fg))
                            .when(!active, |s| s.hover(move |s| s.bg(hover)))
                            .cursor_pointer()
                            .text_xs()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.level = lvl;
                                    cx.notify();
                                }),
                            )
                            .child(format!("{lvl}"))
                    }))),
            )
            .when(self.format.supports_password(), |s| {
                s.child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Password Protection (AES-256):"),
                        )
                        .child(Input::new(&self.password_input))
                        .child(Input::new(&self.verify_input)),
                )
            })
            .children(self.error_msg.as_ref().map(|msg| {
                div()
                    .text_xs()
                    .text_color(t.danger_foreground)
                    .child(msg.clone())
            }))
            .child(
                h_flex()
                    .mt_auto()
                    .justify_end()
                    .gap_2()
                    .child(
                        div()
                            .id("cmp-cancel")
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
                            .id("cmp-ok")
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(accent)
                            .text_color(accent_fg)
                            .cursor_pointer()
                            .text_sm()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| {
                                    this.submit(window, cx);
                                }),
                            )
                            .child("OK"),
                    ),
            )
    }
}
