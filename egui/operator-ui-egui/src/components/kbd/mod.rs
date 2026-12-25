//! `Kbd` (`docs/components/kbd.md`): a keyboard key or shortcut shown inline.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Align, Color32, Painter, Rect, Response, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use crate::core::palette::{mix, tint};
use crate::core::text::{galley, paint_aligned};
use crate::core::theme::Theme;
use crate::core::typography::{SEMIBOLD, TextStyle, Type};
use crate::core::units::{BORDER, Metric, dim, du};

/// The change of `docs/changes/kbd/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-01-2045-shadow-strength-in-the-component";

/// Splits a shortcut such as `Ctrl+Shift+K` or `Ctrl++` into keys.
pub fn split_keys(keys: &str) -> Vec<String> {
    let mut out: Vec<String> = keys
        .split('+')
        .filter(|key| !key.trim().is_empty())
        .map(|key| key.trim().to_owned())
        .collect();
    if keys.ends_with("++") || keys == "+" {
        out.push("+".into());
    }
    out
}

/// Width class of a key cap, following a physical keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyWidth {
    Normal,
    /// Modifier and editing keys such as Shift, Enter, Tab, Backspace.
    Wide,
    Space,
}

/// The text printed on a key cap and its width.
pub fn key_cap(key: &str) -> (String, KeyWidth) {
    let lower = key.to_ascii_lowercase();
    let arrow = match lower.as_str() {
        "up" | "arrowup" => Some("\u{2191}"),
        "down" | "arrowdown" => Some("\u{2193}"),
        "left" | "arrowleft" => Some("\u{2190}"),
        "right" | "arrowright" => Some("\u{2192}"),
        _ => None,
    };
    if let Some(arrow) = arrow {
        return (arrow.to_owned(), KeyWidth::Normal);
    }
    let width = match lower.as_str() {
        "space" => KeyWidth::Space,
        "shift" | "enter" | "return" | "tab" | "backspace" | "caps" | "capslock" | "ctrl"
        | "control" | "alt" | "option" | "cmd" | "command" | "meta" | "win" | "super" => {
            KeyWidth::Wide
        }
        _ => KeyWidth::Normal,
    };
    (key.to_owned(), width)
}

/// Metric props in DU and TU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct KbdMetrics {
    pub height: Metric,
    pub wide_min_width: Metric,
    pub space_min_width: Metric,
    pub padding_x: Metric,
    pub gap: Metric,
    pub font_size: Metric,
}

pub struct Kbd<'a> {
    keys: &'a str,
    metrics: KbdMetrics,
}

impl<'a> Kbd<'a> {
    pub fn new(keys: &'a str) -> Self {
        Self {
            keys,
            metrics: KbdMetrics::default(),
        }
    }

    pub fn metrics(mut self, metrics: KbdMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let palette = theme.palette;
        let m = self.metrics;
        let height = du(m.height.or(6.5));
        let pad = du(m.padding_x.or(dim::PAD_TIGHT));
        let gap = du(m.gap.or(dim::GAP_MICRO));
        let style = TextStyle::of(Type::Caption)
            .weight(SEMIBOLD)
            .metrics(m.font_size, Metric::UNSET);
        let plus = galley(
            ui,
            theme.rich(theme.text(None, "kbd.plus"), style, palette.text_secondary),
        );
        let caps: Vec<(KeyWidth, std::sync::Arc<egui::Galley>)> = split_keys(self.keys)
            .iter()
            .map(|key| {
                let (text, width) = key_cap(key);
                (
                    width,
                    galley(ui, theme.rich(text, style, palette.text_primary)),
                )
            })
            .collect();
        let key_width = |(width, label): &(KeyWidth, std::sync::Arc<egui::Galley>)| {
            let min = match width {
                KeyWidth::Normal => height,
                KeyWidth::Wide => du(m.wide_min_width.or(11.0)),
                KeyWidth::Space => du(m.space_min_width.or(26.0)),
            };
            (label.size().x + 2.0 * pad + 2.0 * du(dim::GAP_MICRO)).max(min)
        };
        let separators = caps.len().saturating_sub(1) as f32 * (plus.size().x + 2.0 * gap);
        let total = caps.iter().map(key_width).sum::<f32>() + separators;
        let (rect, response) = ui.allocate_exact_size(vec2(total, height), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Group, true, self.keys));
        let painter = ui.painter();
        let mut left = rect.left();
        for (index, cap) in caps.iter().enumerate() {
            if index > 0 {
                let place =
                    Rect::from_min_size(pos2(left + gap, rect.top()), vec2(plus.size().x, height));
                paint_aligned(
                    painter,
                    place,
                    plus.clone(),
                    Align::Center,
                    palette.text_secondary,
                );
                left += plus.size().x + 2.0 * gap;
            }
            let key = Rect::from_min_size(pos2(left, rect.top()), vec2(key_width(cap), height));
            let face = paint_key(painter, key, &palette);
            let align = if cap.0 == KeyWidth::Wide {
                Align::Min
            } else {
                Align::Center
            };
            paint_aligned(
                painter,
                face.shrink2(vec2(pad, 0.0)),
                cap.1.clone(),
                align,
                palette.text_primary,
            );
            left = key.right();
        }
        response
    }
}

/// A rectangle with a vertical gradient from `top` to `bottom`.
fn paint_gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    for (pos, color) in [
        (rect.left_top(), top),
        (rect.right_top(), top),
        (rect.right_bottom(), bottom),
        (rect.left_bottom(), bottom),
    ] {
        mesh.vertices.push(Vertex {
            pos,
            uv: WHITE_UV,
            color,
        });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

/// One key: a soft shadow, the darker body, and the top face. Returns the face.
fn paint_key(painter: &Painter, key: Rect, palette: &crate::Palette) -> Rect {
    painter.rect_filled(
        key.translate(vec2(0.0, BORDER))
            .expand(du(dim::GAP_MICRO) / 2.0),
        du(dim::GAP_MICRO),
        tint(palette.shadow, 0.35),
    );
    let body = mix(palette.background, palette.border_strong, 0.45);
    paint_gradient(painter, key, mix(body, palette.text_primary, 0.2), body);
    painter.rect_stroke(
        key,
        0.0,
        egui::Stroke::new(BORDER, tint(palette.background, 0.6)),
        egui::StrokeKind::Inside,
    );
    let face = Rect::from_min_max(
        pos2(key.left() + du(dim::GAP_MICRO), key.top() + BORDER),
        pos2(
            key.right() - du(dim::GAP_MICRO),
            key.bottom() - du(dim::PAD_TIGHT),
        ),
    );
    let top = mix(palette.surface, palette.text_primary, 0.10);
    paint_gradient(painter, face, mix(top, palette.text_primary, 0.06), top);
    painter.hline(
        face.x_range(),
        face.top() + BORDER / 2.0,
        egui::Stroke::new(BORDER, tint(palette.text_primary, 0.18)),
    );
    face
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;

    #[test]
    fn a_shortcut_splits_at_plus_and_keeps_the_plus_key() {
        assert_eq!(split_keys("Ctrl+Shift+K"), ["Ctrl", "Shift", "K"]);
        assert_eq!(split_keys("Ctrl++"), ["Ctrl", "+"]);
    }

    #[test]
    fn arrows_print_as_arrows_and_modifiers_are_wide() {
        assert_eq!(
            key_cap("ArrowUp"),
            ("\u{2191}".to_owned(), KeyWidth::Normal)
        );
        assert_eq!(key_cap("Shift").1, KeyWidth::Wide);
        assert_eq!(key_cap("Space").1, KeyWidth::Space);
    }

    #[test]
    fn wide_keys_take_their_minimum_width() {
        let mut harness = Harness::new_ui(|ui| {
            Kbd::new("K").show(ui);
            Kbd::new("Alt").show(ui);
        });
        harness.run_steps(1);
        assert_eq!(harness.get_by_label("K").rect().width(), du(6.5));
        assert_eq!(harness.get_by_label("Alt").rect().width(), du(11.0));
    }
}
