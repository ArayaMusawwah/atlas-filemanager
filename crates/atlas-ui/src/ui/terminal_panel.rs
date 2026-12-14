//! Dolphin-style integrated terminal panel (F4) backed by `portable-pty` and
//! `alacritty_terminal`, with bidirectional working-directory sync.

use alacritty_terminal::event::{Event as TermEvent, EventListener};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point as TermPoint, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::cell::Flags as CellFlags;
use alacritty_terminal::term::Config as TermConfig;
use alacritty_terminal::vte::ansi::{Color as AnsiColor, NamedColor, Processor, Rgb};
use alacritty_terminal::Term;
use gpui::prelude::*;
use gpui::{
    canvas, div, fill, point, px, rgb, rgba, size, Bounds, ClipboardItem, ColorExt as _, Context,
    FocusHandle, Focusable, Font, FontStyle, FontWeight, Hsla, KeyDownEvent, Keystroke,
    MouseButton, MouseDownEvent, Pixels, ScrollWheelEvent, SharedString, TextAlign, TextRun,
    Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const DEFAULT_COLS: u16 = 100;
const DEFAULT_ROWS: u16 = 16;
const FONT_SIZE_PX: f32 = 13.0;
const LINE_HEIGHT_PX: f32 = 18.0;
const PAD_X: f32 = 10.0;
const PAD_Y: f32 = 6.0;

fn lock_unpoisoned<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
#[derive(Clone, Copy)]
struct TermGridSize {
    cols: usize,
    lines: usize,
}

impl Dimensions for TermGridSize {
    fn total_lines(&self) -> usize {
        self.lines
    }

    fn screen_lines(&self) -> usize {
        self.lines
    }

    fn columns(&self) -> usize {
        self.cols
    }
}

#[derive(Clone)]
struct PtyEventProxy {
    wakeup_tx: flume::Sender<()>,
    pty_write_tx: flume::Sender<Vec<u8>>,
}

impl EventListener for PtyEventProxy {
    fn send_event(&self, event: TermEvent) {
        match event {
            TermEvent::Wakeup | TermEvent::Title(_) => {
                let _ = self.wakeup_tx.try_send(());
            }
            TermEvent::PtyWrite(text) => {
                let _ = self.pty_write_tx.try_send(text.into_bytes());
            }
            _ => {}
        }
    }
}

pub(crate) struct PtyParts {
    term: Arc<Mutex<Term<PtyEventProxy>>>,
    master: Arc<Mutex<Box<dyn MasterPty + Send>>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    child: Arc<Mutex<Box<dyn Child + Send + Sync>>>,
    child_pid: Option<u32>,
    wakeup_rx: flume::Receiver<()>,
    exited: Arc<std::sync::atomic::AtomicBool>,
}

pub(crate) struct TerminalPanel {
    pub(crate) focus_handle: FocusHandle,
    term: Arc<Mutex<Term<PtyEventProxy>>>,
    master: Arc<Mutex<Box<dyn MasterPty + Send>>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    child: Arc<Mutex<Box<dyn Child + Send + Sync>>>,
    child_pid: Option<u32>,
    cols: u16,
    rows: u16,
    cell_width: f32,
    last_cwd: PathBuf,
    pending_cwd: Option<(PathBuf, Instant)>,
    cwd_tx: flume::Sender<PathBuf>,
    last_cwd_poll: Instant,
    exited: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) pending_focus: bool,
    selecting: bool,
    body_bounds: Option<Bounds<Pixels>>,
}

impl Focusable for TerminalPanel {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TerminalPanel {
    pub(crate) fn spawn_pty(initial_dir: &Path) -> anyhow::Result<PtyParts> {
        let pty_system = native_pty_system();
        let pair = pty_system.openpty(PtySize {
            rows: DEFAULT_ROWS,
            cols: DEFAULT_COLS,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        let shell = default_shell();
        let mut cmd = CommandBuilder::new(&shell);
        if initial_dir.is_dir() {
            cmd.cwd(initial_dir);
        }
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("IN_DOLPHIN", "1");

        let child = pair.slave.spawn_command(cmd)?;
        let child_pid = child.process_id();
        drop(pair.slave);

        let reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        let writer = Arc::new(Mutex::new(writer));

        let (wakeup_tx, wakeup_rx) = flume::bounded::<()>(64);
        let (pty_write_tx, pty_write_rx) = flume::bounded::<Vec<u8>>(64);

        let proxy = PtyEventProxy {
            wakeup_tx: wakeup_tx.clone(),
            pty_write_tx,
        };
        let term_size = TermGridSize {
            cols: usize::from(DEFAULT_COLS),
            lines: usize::from(DEFAULT_ROWS),
        };
        let term = Arc::new(Mutex::new(Term::new(
            TermConfig::default(),
            &term_size,
            proxy,
        )));

        let exited = Arc::new(std::sync::atomic::AtomicBool::new(false));

        // Background PTY output reader -> alacritty_terminal VTE processor.
        {
            let term = Arc::clone(&term);
            let wakeup_tx = wakeup_tx.clone();
            let exited = Arc::clone(&exited);
            std::thread::Builder::new()
                .name("atlas-pty-reader".to_string())
                .spawn(move || {
                    let mut reader = reader;
                    let mut processor: Processor = Processor::new();
                    let mut buf = [0_u8; 8192];
                    loop {
                        match reader.read(&mut buf) {
                            Ok(0) | Err(_) => {
                                exited.store(true, std::sync::atomic::Ordering::Relaxed);
                                let _ = wakeup_tx.try_send(());
                                break;
                            }
                            Ok(n) => {
                                {
                                    let mut guard = lock_unpoisoned(&term);
                                    processor.advance(&mut *guard, &buf[..n]);
                                }
                                let _ = wakeup_tx.try_send(());
                            }
                        }
                    }
                })?;
        }

        // Background writer for terminal responses (e.g. DSR / DA queries).
        {
            let writer = Arc::clone(&writer);
            std::thread::Builder::new()
                .name("atlas-pty-writer".to_string())
                .spawn(move || {
                    while let Ok(bytes) = pty_write_rx.recv() {
                        let mut guard = lock_unpoisoned(&writer);
                        let _ = guard.write_all(&bytes);
                        let _ = guard.flush();
                    }
                })?;
        }

        Ok(PtyParts {
            term,
            master: Arc::new(Mutex::new(pair.master)),
            writer,
            child: Arc::new(Mutex::new(child)),
            child_pid,
            wakeup_rx,
            exited,
        })
    }

    pub(crate) fn from_parts(
        parts: PtyParts,
        initial_dir: PathBuf,
        cwd_tx: flume::Sender<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Self {
        let wakeup_rx = parts.wakeup_rx;
        // Wake up the GPUI entity whenever PTY output arrives.
        cx.spawn(async move |this, cx| {
            while wakeup_rx.recv_async().await.is_ok() {
                if this
                    .update(cx, |panel, cx| {
                        panel.poll_child_cwd();
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        Self {
            focus_handle: cx.focus_handle(),
            term: parts.term,
            master: parts.master,
            writer: parts.writer,
            child: parts.child,
            child_pid: parts.child_pid,
            cols: DEFAULT_COLS,
            rows: DEFAULT_ROWS,
            cell_width: 7.8,
            last_cwd: initial_dir,
            pending_cwd: None,
            cwd_tx,
            last_cwd_poll: Instant::now(),
            exited: parts.exited,
            pending_focus: true,
            selecting: false,
            body_bounds: None,
        }
    }

    pub(crate) fn is_exited(&self) -> bool {
        self.exited.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub(crate) fn sync_from_file_manager(&mut self, dir: &Path) {
        if self.is_exited() || !dir.is_dir() || dir == self.last_cwd {
            return;
        }
        self.last_cwd = dir.to_path_buf();
        self.pending_cwd = Some((dir.to_path_buf(), Instant::now()));
        let cmd = format_cd_command(dir);
        self.write_bytes(cmd.as_bytes());
    }

    fn poll_child_cwd(&mut self) {
        if self.last_cwd_poll.elapsed() < Duration::from_millis(120) {
            return;
        }
        self.last_cwd_poll = Instant::now();
        if let Some(cwd) = read_child_cwd(self.child_pid) {
            if let Some((target, since)) = &self.pending_cwd {
                if cwd == *target {
                    self.pending_cwd = None;
                    self.last_cwd = cwd;
                } else if since.elapsed() >= Duration::from_secs(10) {
                    // Timeout waiting for busy shell `cd`; adopt live cwd without
                    // snapping the file pane back.
                    self.pending_cwd = None;
                    self.last_cwd = cwd;
                }
                return;
            }
            if cwd != self.last_cwd && cwd.is_dir() {
                self.last_cwd = cwd.clone();
                let _ = self.cwd_tx.try_send(cwd);
            }
        }
    }

    fn write_bytes(&self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let mut guard = lock_unpoisoned(&self.writer);
        let _ = guard.write_all(bytes);
        let _ = guard.flush();
    }

    fn resize_if_needed(&mut self, width_px: f32, height_px: f32) {
        let usable_w = (width_px - PAD_X * 2.0).max(self.cell_width);
        let usable_h = (height_px - PAD_Y * 2.0).max(LINE_HEIGHT_PX);
        let cols = ((usable_w / self.cell_width).floor() as u16).clamp(20, 400);
        let rows = ((usable_h / LINE_HEIGHT_PX).floor() as u16).clamp(4, 150);
        if cols == self.cols && rows == self.rows {
            return;
        }
        self.cols = cols;
        self.rows = rows;
        let _ = lock_unpoisoned(&self.master).resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        });
        lock_unpoisoned(&self.term).resize(TermGridSize {
            cols: usize::from(cols),
            lines: usize::from(rows),
        });
    }

    pub(crate) fn process_keystroke(&mut self, ks: &Keystroke, cx: &mut Context<Self>) -> bool {
        // Let F4 toggle the terminal panel closed even while focused.
        if ks.key == "f4"
            && !ks.modifiers.control
            && !ks.modifiers.alt
            && !ks.modifiers.shift
        {
            return false;
        }

        // Ctrl+Shift+C: copy selection (or visible screen) to clipboard.
        if ks.modifiers.control
            && ks.modifiers.shift
            && ks.key.eq_ignore_ascii_case("c")
        {
            let selected = lock_unpoisoned(&self.term).selection_to_string();
            let text = selected.unwrap_or_else(|| self.visible_text_snapshot());
            if !text.is_empty() {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
            return true;
        }

        // Ctrl+Shift+V: paste from clipboard.
        if ks.modifiers.control
            && ks.modifiers.shift
            && ks.key.eq_ignore_ascii_case("v")
        {
            if let Some(item) = cx.read_from_clipboard() {
                if let Some(text) = item.text() {
                    let bracketed = lock_unpoisoned(&self.term)
                        .mode()
                        .contains(alacritty_terminal::term::TermMode::BRACKETED_PASTE);
                    if bracketed {
                        self.write_bytes(b"\x1b[200~");
                        self.write_bytes(text.as_bytes());
                        self.write_bytes(b"\x1b[201~");
                    } else {
                        self.write_bytes(text.as_bytes());
                    }
                }
            }
            return true;
        }

        if let Some(seq) = encode_keystroke(ks) {
            self.write_bytes(&seq);
            lock_unpoisoned(&self.term).scroll_display(Scroll::Bottom);
            cx.notify();
            return true;
        }
        false
    }

    fn handle_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.process_keystroke(&ev.keystroke, cx) {
            window.prevent_default();
            cx.stop_propagation();
        }
    }

    fn point_from_mouse(&self, pos: gpui::Point<Pixels>) -> Option<(TermPoint, Side)> {
        let bounds = self.body_bounds?;
        let rel_x = (f32::from(pos.x) - f32::from(bounds.origin.x) - PAD_X).max(0.0);
        let rel_y = (f32::from(pos.y) - f32::from(bounds.origin.y) - PAD_Y).max(0.0);
        let col = ((rel_x / self.cell_width).floor() as usize)
            .min(usize::from(self.cols).saturating_sub(1));
        let row = ((rel_y / LINE_HEIGHT_PX).floor() as i32)
            .clamp(0, i32::from(self.rows).saturating_sub(1));
        let display_offset = lock_unpoisoned(&self.term).grid().display_offset() as i32;
        let line = Line(row - display_offset);
        let frac = (rel_x % self.cell_width) / self.cell_width;
        let side = if frac < 0.5 { Side::Left } else { Side::Right };
        Some((TermPoint::new(line, Column(col)), side))
    }

    fn start_selection(&mut self, pos: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        if let Some((pt, side)) = self.point_from_mouse(pos) {
            let mut guard = lock_unpoisoned(&self.term);
            guard.selection = Some(Selection::new(SelectionType::Simple, pt, side));
            drop(guard);
            self.selecting = true;
            cx.notify();
        }
    }

    fn update_selection(&mut self, pos: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        if !self.selecting {
            return;
        }
        if let Some((pt, side)) = self.point_from_mouse(pos) {
            let mut guard = lock_unpoisoned(&self.term);
            if let Some(sel) = guard.selection.as_mut() {
                sel.update(pt, side);
            }
            drop(guard);
            cx.notify();
        }
    }

    fn finish_selection(&mut self, cx: &mut Context<Self>) {
        if !self.selecting {
            return;
        }
        self.selecting = false;
        let selected = lock_unpoisoned(&self.term).selection_to_string();
        if let Some(text) = selected {
            if !text.is_empty() {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
        }
        cx.notify();
    }

    fn visible_text_snapshot(&self) -> String {
        let guard = lock_unpoisoned(&self.term);
        let content = guard.renderable_content();
        let mut lines: Vec<String> = vec![String::new(); usize::from(self.rows)];
        for indexed in content.display_iter {
            let row = indexed.point.line.0;
            if row >= 0 && (row as usize) < lines.len() {
                if !indexed
                    .cell
                    .flags
                    .contains(CellFlags::WIDE_CHAR_SPACER)
                {
                    lines[row as usize].push(indexed.cell.c);
                }
            }
        }
        lines
            .into_iter()
            .map(|l| l.trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
            .trim_end()
            .to_string()
    }
}

impl Drop for TerminalPanel {
    fn drop(&mut self) {
        let _ = lock_unpoisoned(&self.child).kill();
    }
}

impl Render for TerminalPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let term_bg: Hsla = gpui::rgb_to_hsla(rgb(0x111318));
        let header_bg: Hsla = theme.secondary;
        let border_col: Hsla = theme.border;
        let muted_fg: Hsla = theme.muted_foreground;
        let fg: Hsla = gpui::rgb_to_hsla(rgb(0xe4e7ef));
        let accent: Hsla = theme.accent;
        let focused = self.focus_handle.is_focused(window);
        if self.pending_focus {
            self.pending_focus = false;
            let handle = self.focus_handle.clone();
            window.on_next_frame(move |window, cx| {
                handle.focus(window, cx);
            });
        }

        let mono_font = Font {
            family: theme.mono_font_family.clone(),
            features: gpui::FontFeatures::disable_ligatures(),
            fallbacks: Some(gpui::FontFallbacks::from_fonts(vec![
                "JetBrains Mono".to_string(),
                "monospace".to_string(),
            ])),
            weight: FontWeight::NORMAL,
            style: FontStyle::Normal,
        };

        // Measure actual monospace glyph width for accurate column sizing.
        let sample_run = TextRun {
            len: 1,
            font: mono_font.clone(),
            color: fg,
            background_color: None,
            underline: None,
            strikethrough: None,
            letter_spacing: None,
        };
        let shaped_m = window
            .text_system()
            .shape_line(SharedString::from("M"), px(FONT_SIZE_PX), &[sample_run], None);
        let measured_w = f32::from(shaped_m.width);
        if measured_w > 2.0 {
            self.cell_width = measured_w;
        }

        let cwd_label = self.last_cwd.display().to_string();
        let view = cx.entity();
        let view_mouse_move = view.clone();
        let view_mouse_up = view.clone();
        let term_arc = Arc::clone(&self.term);
        let cell_w = self.cell_width;

        v_flex()
            .id("terminal-panel")
            .size_full()
            .bg(term_bg)
            .border_t_1()
            .border_color(if focused { accent.opacity(0.6) } else { border_col })
            .occlude()
            .key_context("AtlasTerminal")
            .track_focus(&self.focus_handle)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    this.focus_handle.focus(window, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .capture_key_down(cx.listener(Self::handle_key_down))
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _window, cx| {
                let dy = match ev.delta {
                    gpui::ScrollDelta::Lines(l) | gpui::ScrollDelta::PreciseLines(l) => {
                        l.y.round() as i32
                    }
                    gpui::ScrollDelta::Pixels(p) => (f32::from(p.y) / LINE_HEIGHT_PX).round() as i32,
                };
                if dy != 0 {
                    lock_unpoisoned(&this.term).scroll_display(Scroll::Delta(dy));
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                h_flex()
                    .h(px(28.0))
                    .w_full()
                    .px_3()
                    .items_center()
                    .justify_between()
                    .bg(header_bg)
                    .border_b_1()
                    .border_color(border_col)
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .min_w_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.foreground)
                                    .child("Terminal"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .truncate()
                                    .child(cwd_label),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child("F4"),
                            )
                            .child(
                                div()
                                    .id("terminal-close-btn")
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .cursor_pointer()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .hover(|s| s.bg(theme.muted).text_color(theme.foreground))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation();
                                    })
                                    .on_click(|_, window, cx| {
                                        window.dispatch_action(
                                            Box::new(crate::ToggleTerminal),
                                            cx,
                                        );
                                    })
                                    .child("×"),
                            ),
                    ),
            )
            .child(
                div()
                    .id("terminal-body")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                            this.focus_handle.focus(window, cx);
                            this.start_selection(ev.position, cx);
                            cx.stop_propagation();
                            cx.notify();
                        }),
                    )
                    .on_mouse_move(move |ev: &gpui::MouseMoveEvent, _window, cx| {
                        view_mouse_move.update(cx, |this, cx| {
                            if this.selecting {
                                this.update_selection(ev.position, cx);
                            }
                        });
                    })
                    .on_mouse_up(
                        MouseButton::Left,
                        move |_ev: &gpui::MouseUpEvent, _window, cx| {
                            view_mouse_up.update(cx, |this, cx| {
                                this.finish_selection(cx);
                            });
                        },
                    )
                    .child(
                        canvas(
                            move |bounds, _window, cx| {
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                view.update(cx, |panel, _| {
                                    panel.body_bounds = Some(bounds);
                                    panel.resize_if_needed(w, h);
                                });
                                bounds
                            },
                            move |bounds: Bounds<Pixels>, _, window, cx| {
                                paint_terminal_grid(
                                    bounds,
                                    &term_arc,
                                    &mono_font,
                                    cell_w,
                                    focused,
                                    accent,
                                    window,
                                    cx,
                                );
                            },
                        )
                        .size_full(),
                    ),
            )
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_terminal_grid(
    bounds: Bounds<Pixels>,
    term_arc: &Arc<Mutex<Term<PtyEventProxy>>>,
    mono_font: &Font,
    cell_w: f32,
    focused: bool,
    accent: Hsla,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    let origin_x = f32::from(bounds.origin.x) + PAD_X;
    let origin_y = f32::from(bounds.origin.y) + PAD_Y;
    let max_rows = ((f32::from(bounds.size.height) - PAD_Y * 2.0) / LINE_HEIGHT_PX).floor() as usize;

    let guard = lock_unpoisoned(term_arc);
    let content = guard.renderable_content();
    let display_offset = content.display_offset as i32;
    let selection = content.selection;
    let default_bg = Rgb {
        r: 0x11,
        g: 0x13,
        b: 0x18,
    };
    let default_fg = Rgb {
        r: 0xe4,
        g: 0xe7,
        b: 0xef,
    };

    let mut row_cells: Vec<Vec<(usize, char, Hsla, Option<Hsla>, CellFlags, bool)>> =
        vec![Vec::new(); max_rows.max(1)];

    for indexed in content.display_iter {
        let row_idx = indexed.point.line.0 + display_offset;
        if row_idx < 0 || (row_idx as usize) >= row_cells.len() {
            continue;
        }
        let col_idx = indexed.point.column.0;
        let flags = indexed.cell.flags;
        if flags.contains(CellFlags::WIDE_CHAR_SPACER) {
            continue;
        }
        let is_selected = selection.is_some_and(|sel| sel.contains_cell(&indexed, content.cursor.point, content.cursor.shape));

        let mut fg_rgb = resolve_color(indexed.cell.fg, content.colors, default_fg);
        let mut bg_rgb = resolve_color(indexed.cell.bg, content.colors, default_bg);
        if flags.contains(CellFlags::INVERSE) {
            std::mem::swap(&mut fg_rgb, &mut bg_rgb);
        }

        let bg_opt = if bg_rgb == default_bg {
            None
        } else {
            Some(rgb_to_hsla(bg_rgb, 1.0))
        };
        let fg_alpha = if flags.contains(CellFlags::DIM) {
            0.65
        } else {
            1.0
        };
        let fg_hsla = rgb_to_hsla(fg_rgb, fg_alpha);
        row_cells[row_idx as usize].push((col_idx, indexed.cell.c, fg_hsla, bg_opt, flags, is_selected));
    }

    let cursor = content.cursor;
    drop(guard);

    for (row_idx, cells) in row_cells.iter().enumerate() {
        let y = origin_y + (row_idx as f32) * LINE_HEIGHT_PX;
        if y + LINE_HEIGHT_PX > f32::from(bounds.bottom()) {
            break;
        }

        // Paint non-default cell backgrounds and selection highlights first.
        for &(col_idx, _, _, bg_opt, _, is_selected) in cells {
            if let Some(bg_col) = bg_opt {
                let x = origin_x + (col_idx as f32) * cell_w;
                window.paint_quad(fill(
                    Bounds::new(point(px(x), px(y)), size(px(cell_w + 0.5), px(LINE_HEIGHT_PX))),
                    bg_col,
                ));
            }
            if is_selected {
                let x = origin_x + (col_idx as f32) * cell_w;
                window.paint_quad(fill(
                    Bounds::new(point(px(x), px(y)), size(px(cell_w + 0.5), px(LINE_HEIGHT_PX))),
                    accent.opacity(0.35),
                ));
            }
        }

        // Paint text snapped to exact column grid so selection coordinates match visual glyphs.
        let mut idx = 0_usize;
        while idx < cells.len() {
            let (start_col, ch, _, _, _, _) = cells[idx];
            if ch == ' ' || ch == '\0' {
                idx += 1;
                continue;
            }
            // Group contiguous printable ASCII characters for fast shaping;
            // non-ASCII / wide glyphs are painted individually at their exact column X.
            let mut run_text = String::new();
            let mut runs: Vec<TextRun> = Vec::new();
            let mut expected_col = start_col;
            while idx < cells.len() {
                let (col_idx, c, fg_hsla, _, flags, _) = cells[idx];
                if col_idx != expected_col || c == ' ' || c == '\0' {
                    break;
                }
                if !c.is_ascii() && !run_text.is_empty() {
                    break;
                }
                let start_len = run_text.len();
                run_text.push(c);
                let byte_len = run_text.len() - start_len;
                let mut font = mono_font.clone();
                if flags.contains(CellFlags::BOLD) {
                    font.weight = FontWeight::BOLD;
                }
                if flags.contains(CellFlags::ITALIC) {
                    font.style = FontStyle::Italic;
                }
                runs.push(TextRun {
                    len: byte_len,
                    font,
                    color: fg_hsla,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                    letter_spacing: None,
                });
                expected_col = col_idx + if flags.contains(CellFlags::WIDE_CHAR) { 2 } else { 1 };
                idx += 1;
                if !c.is_ascii() {
                    break;
                }
            }
            if !run_text.is_empty() {
                let x = origin_x + (start_col as f32) * cell_w;
                let shaped = window.text_system().shape_line(
                    SharedString::from(run_text),
                    px(FONT_SIZE_PX),
                    &runs,
                    None,
                );
                let _ = shaped.paint(
                    point(px(x), px(y + 1.0)),
                    px(LINE_HEIGHT_PX),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
        }
    }

    // Paint cursor.
    let TermPoint { line: Line(c_row_raw), column: Column(c_col) } = cursor.point;
    let c_row = c_row_raw + display_offset;
    if c_row >= 0 && (c_row as usize) < max_rows {
        let cx_px = origin_x + (c_col as f32) * cell_w;
        let cy_px = origin_y + (c_row as f32) * LINE_HEIGHT_PX;
        let cursor_col = if focused {
            accent.opacity(0.75)
        } else {
            gpui::rgb_to_hsla(rgba(0xe4e7ef55))
        };
        window.paint_quad(fill(
            Bounds::new(point(px(cx_px), px(cy_px + 1.0)), size(px(cell_w), px(LINE_HEIGHT_PX - 2.0))),
            cursor_col,
        ));
    }
}

fn rgb_to_hsla(c: Rgb, alpha: f32) -> Hsla {
    let packed = (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b);
    gpui::rgb_to_hsla(rgb(packed)).opacity(alpha)
}

fn resolve_color(
    color: AnsiColor,
    colors: &alacritty_terminal::term::color::Colors,
    fallback: Rgb,
) -> Rgb {
    match color {
        AnsiColor::Spec(rgb) => rgb,
        AnsiColor::Named(named) => {
            if let Some(rgb) = colors[named] {
                return rgb;
            }
            named_color_fallback(named, fallback)
        }
        AnsiColor::Indexed(idx) => {
            if let Some(rgb) = colors[usize::from(idx)] {
                return rgb;
            }
            indexed_color_fallback(idx, fallback)
        }
    }
}

const fn named_color_fallback(named: NamedColor, fallback: Rgb) -> Rgb {
    match named {
        NamedColor::Black => Rgb { r: 0x1e, g: 0x20, b: 0x29 },
        NamedColor::Red => Rgb { r: 0xf7, g: 0x76, b: 0x8e },
        NamedColor::Green => Rgb { r: 0x9e, g: 0xce, b: 0x6a },
        NamedColor::Yellow => Rgb { r: 0xe0, g: 0xaf, b: 0x68 },
        NamedColor::Blue => Rgb { r: 0x7a, g: 0xa2, b: 0xf7 },
        NamedColor::Magenta => Rgb { r: 0xbb, g: 0x9a, b: 0xf7 },
        NamedColor::Cyan => Rgb { r: 0x7d, g: 0xcf, b: 0xff },
        NamedColor::White => Rgb { r: 0xc0, g: 0xca, b: 0xf5 },
        NamedColor::BrightBlack => Rgb { r: 0x56, g: 0x5f, b: 0x89 },
        NamedColor::BrightRed => Rgb { r: 0xff, g: 0x7a, b: 0x93 },
        NamedColor::BrightGreen => Rgb { r: 0xb9, g: 0xf2, b: 0x7c },
        NamedColor::BrightYellow => Rgb { r: 0xff, g: 0x9e, b: 0x64 },
        NamedColor::BrightBlue => Rgb { r: 0x7d, g: 0xa6, b: 0xff },
        NamedColor::BrightMagenta => Rgb { r: 0xc0, g: 0x99, b: 0xff },
        NamedColor::BrightCyan => Rgb { r: 0x0d, g: 0xb9, b: 0xd7 },
        NamedColor::BrightWhite => Rgb { r: 0xe4, g: 0xe7, b: 0xef },
        NamedColor::Foreground | NamedColor::BrightForeground => fallback,
        NamedColor::Background => Rgb { r: 0x11, g: 0x13, b: 0x18 },
        _ => fallback,
    }
}

fn indexed_color_fallback(idx: u8, fallback: Rgb) -> Rgb {
    if idx < 16 {
        let named = match idx {
            0 => NamedColor::Black,
            1 => NamedColor::Red,
            2 => NamedColor::Green,
            3 => NamedColor::Yellow,
            4 => NamedColor::Blue,
            5 => NamedColor::Magenta,
            6 => NamedColor::Cyan,
            7 => NamedColor::White,
            8 => NamedColor::BrightBlack,
            9 => NamedColor::BrightRed,
            10 => NamedColor::BrightGreen,
            11 => NamedColor::BrightYellow,
            12 => NamedColor::BrightBlue,
            13 => NamedColor::BrightMagenta,
            14 => NamedColor::BrightCyan,
            _ => NamedColor::BrightWhite,
        };
        return named_color_fallback(named, fallback);
    }
    if idx < 232 {
        let c = idx - 16;
        let r = c / 36;
        let g = (c % 36) / 6;
        let b = c % 6;
        let ch = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
        return Rgb {
            r: ch(r),
            g: ch(g),
            b: ch(b),
        };
    }
    let gray = 8 + (idx - 232) * 10;
    Rgb {
        r: gray,
        g: gray,
        b: gray,
    }
}

fn encode_keystroke(ks: &Keystroke) -> Option<Vec<u8>> {
    let ctrl = ks.modifiers.control;
    let alt = ks.modifiers.alt;

    if ctrl && !alt {
        if ks.key.len() == 1 {
            let b = ks.key.as_bytes()[0].to_ascii_lowercase();
            if b.is_ascii_lowercase() {
                return Some(vec![b - b'a' + 1]);
            }
            match b {
                b'[' => return Some(vec![0x1b]),
                b'\\' => return Some(vec![0x1c]),
                b']' => return Some(vec![0x1d]),
                b'^' | b'6' => return Some(vec![0x1e]),
                b'_' | b'-' => return Some(vec![0x1f]),
                _ => {}
            }
        }
    }

    // Modified navigation / editing keys (Alt+Backspace, Ctrl/Alt+Arrow, etc.)
    if alt && !ctrl {
        match ks.key.as_str() {
            "backspace" => return Some(vec![0x1b, 0x7f]),
            "enter" => return Some(vec![0x1b, b'\r']),
            "left" => return Some(b"\x1b[1;3D".to_vec()),
            "right" => return Some(b"\x1b[1;3C".to_vec()),
            "up" => return Some(b"\x1b[1;3A".to_vec()),
            "down" => return Some(b"\x1b[1;3B".to_vec()),
            _ => {}
        }
    }
    if ctrl && !alt {
        match ks.key.as_str() {
            "backspace" => return Some(vec![0x17]), // ^W (backward-kill-word)
            "left" => return Some(b"\x1b[1;5D".to_vec()),
            "right" => return Some(b"\x1b[1;5C".to_vec()),
            "up" => return Some(b"\x1b[1;5A".to_vec()),
            "down" => return Some(b"\x1b[1;5B".to_vec()),
            _ => {}
        }
    }

    let seq: Option<&[u8]> = match ks.key.as_str() {
        "enter" => Some(b"\r"),
        "space" if ks.key_char.is_none() => Some(b" "),
        "backspace" => Some(b"\x7f"),
        "tab" => Some(if ks.modifiers.shift { b"\x1b[Z" } else { b"\t" }),
        "escape" => Some(b"\x1b"),
        "up" => Some(b"\x1b[A"),
        "down" => Some(b"\x1b[B"),
        "right" => Some(b"\x1b[C"),
        "left" => Some(b"\x1b[D"),
        "home" => Some(b"\x1b[H"),
        "end" => Some(b"\x1b[F"),
        "insert" => Some(b"\x1b[2~"),
        "delete" => Some(b"\x1b[3~"),
        "pageup" => Some(b"\x1b[5~"),
        "pagedown" => Some(b"\x1b[6~"),
        "f1" => Some(b"\x1bOP"),
        "f2" => Some(b"\x1bOQ"),
        "f3" => Some(b"\x1bOR"),
        "f5" => Some(b"\x1b[15~"),
        "f6" => Some(b"\x1b[17~"),
        "f7" => Some(b"\x1b[18~"),
        "f8" => Some(b"\x1b[19~"),
        "f9" => Some(b"\x1b[20~"),
        "f10" => Some(b"\x1b[21~"),
        "f11" => Some(b"\x1b[23~"),
        "f12" => Some(b"\x1b[24~"),
        _ => None,
    };

    if let Some(bytes) = seq {
        return Some(bytes.to_vec());
    }

    if let Some(ch) = ks.key_char.as_deref() {
        let mut out = Vec::new();
        if alt {
            out.push(0x1b);
        }
        out.extend_from_slice(ch.as_bytes());
        return Some(out);
    }

    if !ctrl && ks.key.len() == 1 {
        let mut out = Vec::with_capacity(2);
        if alt {
            out.push(0x1b);
        }
        let mut b = ks.key.as_bytes()[0];
        if !ks.modifiers.shift {
            b = b.to_ascii_lowercase();
        }
        out.push(b);
        return Some(out);
    }

    None
}

fn default_shell() -> String {
    #[cfg(unix)]
    {
        std::env::var("SHELL")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/bin/sh".to_string())
    }
    #[cfg(windows)]
    {
        std::env::var("COMSPEC")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "powershell.exe".to_string())
    }
}

fn format_cd_command(dir: &Path) -> String {
    let raw = dir.to_string_lossy();
    #[cfg(unix)]
    {
        let escaped = raw.replace('\'', "'\\''");
        format!(" cd -- '{escaped}'\n")
    }
    #[cfg(windows)]
    {
        let escaped = raw.replace('"', "\"\"");
        format!("cd /d \"{escaped}\"\r\n")
    }
}

fn read_child_cwd(pid: Option<u32>) -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        let pid = pid?;
        std::fs::read_link(format!("/proc/{pid}/cwd")).ok()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pty_echo_roundtrip() {
        let parts = TerminalPanel::spawn_pty(Path::new("/tmp")).expect("spawn pty");
        {
            let mut w = lock_unpoisoned(&parts.writer);
            w.write_all(b"echo ATLAS_PTY_OK\r").expect("write");
            w.flush().expect("flush");
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut found = false;
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            let guard = lock_unpoisoned(&parts.term);
            let content = guard.renderable_content();
            let mut text = String::new();
            for cell in content.display_iter {
                text.push(cell.cell.c);
            }
            if text.contains("ATLAS_PTY_OK") {
                found = true;
                break;
            }
        }
        let _ = lock_unpoisoned(&parts.child).kill();
        assert!(found, "expected ATLAS_PTY_OK in terminal grid");
    }
}
