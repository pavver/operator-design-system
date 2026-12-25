//! Painting a slider: the track with its fill and ticks, the thumb with its content, the focus
//! ring and the value tooltip.

use egui::{Color32, Id, LayerId, Order, Painter, Pos2, Rect, Stroke, StrokeKind, Ui, pos2, vec2};

use super::model::Scale;
use super::{SliderMetrics, ThumbSlot};
use crate::core::action::Outcome;
use crate::core::border::{Bounds, Outline, Ring, paint_border, result_color};
use crate::core::icon::{Icon, paint_icon};
use crate::core::palette::{mix, tint};
use crate::core::spinner::paint_spinner;
use crate::core::state::{ControlState, Look};
use crate::core::text::galley;
use crate::core::theme::Theme;
use crate::core::typography::{BOLD, TextStyle, Type};
use crate::core::units::{BORDER, dim, du};

/// What one frame of a slider paints.
pub(super) struct Painted<'t> {
    pub theme: &'t Theme,
    pub metrics: SliderMetrics,
    pub scale: Scale,
    pub rail: Rect,
    pub look: &'t Look,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
    /// The success and error icons.
    pub icons: (Icon, Icon),
}

impl Painted<'_> {
    /// Paints the slider with the thumb at `value`; `tooltip` is the id of a shown tooltip.
    pub fn paint(&self, ui: &Ui, value: f32, thumb: Option<ThumbSlot<'_>>, tooltip: Option<Id>) {
        let m = self.metrics;
        let painter = ui.painter();
        let fraction = self.scale.fraction(value);
        let track_height = du(m.track_height.or(2.0));
        let track =
            Rect::from_center_size(self.rail.center(), vec2(self.rail.width(), track_height));
        self.paint_track(painter, track, fraction);
        let side = du(m.thumb_size.or(dim::ICON_LARGE));
        let center = pos2(
            self.rail.left() + self.rail.width() * fraction,
            self.rail.center().y,
        );
        let thumb_rect = Rect::from_center_size(center, vec2(side, side));
        self.paint_thumb(ui, thumb_rect, thumb);
        if self.focused && !self.disabled {
            let ring = Ring {
                width: du(m.focus_width.or(dim::BORDER_THICK)),
                gap: du(m.focus_offset.or(dim::GAP_MICRO)),
                color: self.theme.palette.accent,
            };
            ring.paint(painter, Bounds::Capsule(thumb_rect));
        }
        if let Some(id) = tooltip {
            self.paint_tooltip(ui, id, center, value);
        }
    }

    /// The base outline of a part: hovered while idle, else its state.
    fn outline(&self, state: ControlState) -> Outline {
        let state = match (self.disabled, state, self.hovered) {
            (true, _, _) => ControlState::Disabled,
            (false, ControlState::Idle, true) => ControlState::Pressed,
            (false, state, _) => state,
        };
        Outline::of(state, &self.theme.palette)
    }

    fn paint_track(&self, painter: &Painter, track: Rect, fraction: f32) {
        let palette = &self.theme.palette;
        painter.rect_filled(track, 0.0, palette.surface);
        let fill = if self.disabled {
            palette.text_disabled
        } else {
            tint(palette.accent, 0.35)
        };
        let filled = Rect::from_min_max(
            track.min,
            pos2(track.left() + track.width() * fraction, track.bottom()),
        );
        painter.rect_filled(filled, 0.0, fill);
        let tick = du(self.metrics.tick_size.or(dim::PAD_TIGHT)) / 2.0;
        for at in self.scale.ticks() {
            let lit = at <= fraction + 0.0001;
            let color = match (self.disabled, lit) {
                (true, true) => tint(palette.text_disabled, 0.6),
                (true, false) => tint(palette.text_disabled, 0.4),
                (false, true) => palette.accent,
                (false, false) => tint(palette.border, 0.7),
            };
            painter.circle_filled(
                pos2(track.left() + track.width() * at, track.center().y),
                tick,
                color,
            );
        }
        let outline = self.outline(self.look.state());
        paint_border(
            painter,
            track,
            outline,
            self.look,
            self.look.handoff(),
            palette,
        );
    }

    fn paint_thumb(&self, ui: &Ui, rect: Rect, slot: Option<ThumbSlot<'_>>) {
        let palette = &self.theme.palette;
        let painter = ui.painter();
        let (fill, base) = if self.disabled {
            (palette.disabled_surface, palette.text_disabled)
        } else {
            (palette.surface, palette.accent)
        };
        painter.circle_filled(rect.center(), rect.width() / 2.0, fill);
        // The thumb keeps a static outline: the track shows the pending segment.
        let mut static_look = *self.look;
        static_look.pending = None;
        let outline = self.outline(static_look.state());
        paint_border(
            painter,
            Bounds::Capsule(rect),
            outline,
            &static_look,
            0.0,
            palette,
        );
        let rest = self.paint_status(ui, rect, base);
        let color = tint(base, rest);
        match slot {
            Some(paint) => paint(ui, rect, color),
            None => {
                let dot = du(self.metrics.dot_size.or(dim::PAD_SMALL)) / 2.0;
                painter.circle_filled(rect.center(), dot, color);
            }
        }
    }

    /// Paints the spinner or the result icon in the thumb and gives the opacity of the idle
    /// content, which fades back in at the hand-off and as a result fades out.
    fn paint_status(&self, ui: &Ui, rect: Rect, base: Color32) -> f32 {
        let m = self.metrics;
        let palette = &self.theme.palette;
        let look = self.look;
        if look.is_pending() {
            let rest = look.handoff();
            let size = du(m.spinner_size.or(3.0));
            let width = du(m.spinner_stroke.or(dim::SPINNER_STROKE));
            let color = tint(palette.pending, 1.0 - rest);
            paint_spinner(ui, ui.painter(), rect.center(), size, width, color);
            return rest;
        }
        let Some(outcome) = look.result else {
            return 1.0;
        };
        let icon = match outcome {
            Outcome::Success => self.icons.0,
            Outcome::Error => self.icons.1,
        };
        let color = mix(base, result_color(outcome, palette), look.result_alpha);
        let size = du(m.icon_size.or(dim::ICON_XSMALL));
        paint_icon(
            ui,
            icon,
            rect.center(),
            size,
            tint(color, look.result_alpha),
        );
        1.0 - look.result_alpha
    }

    /// The value above the thumb, in the tooltip layer.
    fn paint_tooltip(&self, ui: &Ui, id: Id, center: Pos2, value: f32) {
        let m = self.metrics;
        let palette = &self.theme.palette;
        let style = TextStyle::of(Type::Caption)
            .weight(BOLD)
            .metrics(m.font_size, m.line_height);
        let text = galley(
            ui,
            self.theme
                .rich(self.scale.text(value), style, palette.text_primary),
        );
        let pad = vec2(
            du(m.tooltip_padding_x.or(dim::PAD_SMALL)),
            du(m.tooltip_padding_y.or(dim::GAP_MICRO)),
        );
        let size = text.size() + 2.0 * pad;
        let top = center.y - du(m.tooltip_offset.or(10.0));
        let rect = Rect::from_min_size(pos2(center.x - size.x / 2.0, top).round(), size);
        let painter = ui
            .ctx()
            .layer_painter(LayerId::new(Order::Tooltip, id.with("tooltip")));
        painter.rect_filled(rect, 0.0, palette.surface);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(BORDER, palette.border),
            StrokeKind::Inside,
        );
        painter.galley(rect.min + pad, text, Color32::PLACEHOLDER);
    }
}
