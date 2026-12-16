//! Visual shortcut editor, using the same action registry as keyboard dispatch.

use super::painter::PanelStyle;
use super::text::text_width;
use crate::app::{App, Hit};
use crate::config::with_alpha;
use crate::draw::{DrawList, LAYER_CONTENT, LAYER_MODAL};
use crate::font::{CellMetrics, FontSize};
use crate::layout::Rect;
use crate::shortcuts::{self, ACTIONS};

impl App {
    pub(super) fn draw_shortcuts(&mut self, list: &mut DrawList, hovered: &Option<Hit>) {
        self.shortcuts.rect = None;
        if !self.shortcuts.open {
            return;
        }
        let s = self.scale;
        let ui = self.fonts().metrics(FontSize::Ui);
        let pad = 18.0 * s;
        let width = (700.0 * s).min(self.frame.width - 24.0 * s);
        let top = self.frame.tabbar.bottom() + 8.0 * s;
        let bottom = self.frame.status.y - 10.0 * s;
        let header_h = ui.height + 28.0 * s;
        let message = self.shortcuts.message.as_deref().unwrap_or("Changes save immediately. Reset restores factory keys.");
        let message_lines = wrap_message(message, width - 2.0 * pad, &ui);
        let info_h = 2.0 * (ui.height + 6.0 * s) + message_lines.len() as f32 * (ui.height + 4.0 * s) + 10.0 * s;
        let row_h = 2.0 * ui.height + 36.0 * s;
        let section_h = ui.height + 20.0 * s;
        let sections = ACTIONS.iter().enumerate().filter(|(i, spec)| *i == 0 || ACTIONS[*i - 1].section != spec.section).count();
        let content_h = ACTIONS.len() as f32 * row_h + sections as f32 * section_h + 115.0 * s;
        let height = (header_h + info_h + content_h).min(bottom - top).max(header_h);
        let panel = Rect::new((self.frame.width - width - 12.0 * s).round(), top.round(), width.round(), height.round());
        let body_top = panel.y + header_h + info_h;
        let max_scroll = (content_h - (panel.bottom() - body_top)).max(0.0);
        self.shortcuts.scroll = self.shortcuts.scroll.min(max_scroll);
        self.shortcuts.rect = Some(panel);

        list.set_layer(LAYER_MODAL);
        let mut p = self.painter(list, hovered.as_ref());
        let radius = 12.0 * s;
        p.panel(
            panel,
            &PanelStyle {
                radius,
                border_radius: radius + 1.0,
                shadow_radius: radius,
                shadows: 4,
                shadow_alpha: 0.07,
                background: with_alpha(p.theme.chrome_background, 0.98),
            },
        );
        p.clip = panel.clip();
        p.hit(panel, Hit::ShortcutsPanel);
        p.panel_header(
            Rect::new(panel.x, panel.y, panel.w, header_h),
            pad,
            "\u{f11c}",
            "Keyboard shortcuts",
            panel.w - 2.0 * pad,
            Hit::ShortcutsClose,
        );
        let x = panel.x + pad;
        let inner = panel.w - 2.0 * pad;
        let profile = if self.config.profile.is_empty() { "Default" } else { &self.config.profile };
        let y = panel.y + header_h + 4.0 * s;
        p.text(x, y, &format!("Editing: {profile} (window shortcuts)"), p.theme.accent, inner);
        p.text(x, y + ui.height + 6.0 * s, "Click a binding. Press keys. Esc cancels.", p.theme.chrome_dim, inner);
        for (i, line) in message_lines.iter().enumerate() {
            p.text(x, y + 2.0 * (ui.height + 6.0 * s) + i as f32 * (ui.height + 4.0 * s), line, p.theme.foreground, inner);
        }
        p.separator(x, body_top - 4.0 * s, inner);

        let body = [panel.x, body_top, panel.right(), panel.bottom() - 4.0 * s];
        p.clip = body;
        p.list.set_clip(body);
        let mut y = body_top - self.shortcuts.scroll;
        let mut section = "";
        for (i, spec) in ACTIONS.iter().enumerate() {
            if spec.section != section {
                section = spec.section;
                p.heading(x, y + 8.0 * s, section, inner);
                y += section_h;
            }
            if y + row_h > body_top && y < panel.bottom() {
                let recording = self.shortcuts.recording == Some(i);
                p.text(x, y + 3.0 * s, spec.label, p.theme.foreground, inner);
                let by = y + ui.height + 10.0 * s;
                let disable_w = p.chip_width("Disable");
                let reset_w = p.chip_width("Reset");
                let binding_w = inner - disable_w - reset_w - 16.0 * s;
                let r = Rect::new(x, by, binding_w.max(36.0 * s), p.chip_height());
                let text = if recording { "Press keys...".into() } else { shortcuts::labels(&self.config.bindings, spec.action) };
                let bg = if recording || p.is_hovered(&Hit::ShortcutRecord(i)) {
                    with_alpha(p.theme.accent, 0.2)
                } else {
                    p.theme.chrome_highlight
                };
                let fg = if recording { p.theme.accent } else { p.theme.foreground };
                p.fill(r, 6.0 * s, bg);
                p.text(r.x + 10.0 * s, by + 5.0 * s, &text, fg, r.w - 20.0 * s);
                p.hit(r, Hit::ShortcutRecord(i));
                let bx = r.right() + 8.0 * s;
                p.chip(bx, by, "Disable", false, Hit::ShortcutDisable(i));
                p.chip(bx + disable_w + 8.0 * s, by, "Reset", false, Hit::ShortcutReset(i));
            }
            y += row_h;
        }
        p.heading(x, y + 8.0 * s, "Mouse controls", inner);
        p.text(x, y + ui.height + 20.0 * s, "Ctrl+click opens links; middle-click pastes.", p.theme.chrome_dim, inner);
        p.text(x, y + 2.0 * ui.height + 28.0 * s, "Shift+drag selects in apps; drag dividers to resize.", p.theme.chrome_dim, inner);
        if max_scroll > 0.0 {
            let viewport = (body[3] - body[1]).max(1.0);
            let thumb_h = (viewport * viewport / content_h).max(20.0 * s).min(viewport);
            let thumb_y = body[1] + (viewport - thumb_h) * self.shortcuts.scroll / max_scroll;
            p.list.rounded(panel.right() - 7.0 * s, thumb_y, 3.0 * s, thumb_h, 1.5 * s, with_alpha(p.theme.chrome_dim, 0.7));
        }
        p.list.set_clip(crate::draw::NO_CLIP);
        p.list.set_layer(LAYER_CONTENT);
        let hits = p.hits;
        // Clip interactive rows as well as drawing: hidden controls cannot intercept clicks.
        for (r, hit) in hits {
            if matches!(hit, Hit::ShortcutsPanel | Hit::ShortcutsClose) {
                self.add_hit(r, hit);
            } else {
                let y0 = r.y.max(body_top);
                let y1 = r.bottom().min(body[3]);
                if y1 > y0 {
                    self.add_hit(Rect::new(r.x, y0, r.w, y1 - y0), hit);
                }
            }
        }
    }
}

fn wrap_message(message: &str, width: f32, ui: &CellMetrics) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in message.split_whitespace() {
        let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if !line.is_empty() && text_width(&candidate, ui) > width {
            lines.push(std::mem::take(&mut line));
            line.push_str(word);
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}
