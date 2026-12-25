//! `Tooltip` (`docs/components/tooltip.md`): a short passive hint attached to a control.

use egui::{Context, Id, LayerId, Order, Rect, Response, Ui, Vec2, pos2, vec2};

use crate::core::elevation::{paint_raised_outline, paint_raised_shadow};
use crate::core::motion::{Preset, durations, standard};
use crate::core::text::limited;
use crate::core::theme::Theme;
use crate::core::typography::{TextStyle, Type};
use crate::core::units::{Metric, dim, du, secs};

/// The change of `docs/changes/tooltip/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-07-1715-removed-anchor";

/// At most this many lines, then an ellipsis.
const MAX_LINES: usize = 6;

/// Metric props in DU and TU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct TooltipMetrics {
    pub padding_y: Metric,
    pub padding_x: Metric,
    pub shadow_blur: Metric,
    pub font_size: Metric,
    pub line_height: Metric,
    pub offset: Metric,
    pub max_width: Metric,
}

/// A hint for one anchor. Build it each frame and [`show`](Tooltip::show) it for the anchor's
/// response.
pub struct Tooltip<'a> {
    text: &'a str,
    delay_ms: u32,
    enabled: bool,
    metrics: TooltipMetrics,
}

/// What the tooltip of one anchor remembers between frames.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Memory {
    hover_since: Option<f64>,
    /// Escape closed it; it stays closed until the anchor loses focus.
    dismissed: bool,
    /// Where it was last shown, so the exit fade stays in place.
    rect: Option<Rect>,
}

impl Memory {
    /// Notes since when the anchor is hovered without a press or a scroll.
    fn track_hover(&mut self, hovering: bool, now: f64) {
        if hovering {
            self.hover_since.get_or_insert(now);
        } else {
            self.hover_since = None;
        }
    }

    /// Escape dismisses the tooltip of the focused anchor until the focus leaves it.
    fn track_focus(&mut self, focused: bool, escape: bool) {
        self.dismissed = focused && (self.dismissed || escape);
    }
}

/// Where the bubble of `size` goes: centered above the anchor, below when there is no room above,
/// clamped horizontally to `screen`.
pub fn place(anchor: Rect, size: Vec2, offset: f32, screen: Rect) -> Rect {
    let above = anchor.top() - offset - size.y;
    let y = if above >= screen.top() {
        above
    } else {
        anchor.bottom() + offset
    };
    let x = (anchor.center().x - size.x / 2.0)
        .clamp(screen.left(), (screen.right() - size.x).max(screen.left()));
    Rect::from_min_size(pos2(x, y), size)
}

impl<'a> Tooltip<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            delay_ms: durations::TOOLTIP_SHOW_DELAY_MS,
            enabled: true,
            metrics: TooltipMetrics::default(),
        }
    }

    pub fn delay_ms(mut self, delay_ms: u32) -> Self {
        self.delay_ms = delay_ms;
        self
    }

    /// A disabled tooltip never opens and hides at once.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn metrics(mut self, metrics: TooltipMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// Whether the tooltip should be open this frame, updating what it remembers.
    fn wanted(&self, ctx: &Context, anchor: &Response, memory: &mut Memory, now: f64) -> bool {
        if !self.enabled || self.text.is_empty() {
            *memory = Memory::default();
            return false;
        }
        let scrolled = ctx.input(|input| input.smooth_scroll_delta != Vec2::ZERO);
        let pressed =
            anchor.is_pointer_button_down_on() || ctx.input(|input| input.pointer.any_pressed());
        memory.track_hover(anchor.hovered() && !pressed && !scrolled, now);
        let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        memory.track_focus(anchor.has_focus(), escape);
        let by_hover = memory
            .hover_since
            .is_some_and(|since| now - since >= f64::from(secs(self.delay_ms)));
        let by_focus = anchor.has_focus() && !memory.dismissed && !pressed;
        by_hover || by_focus
    }

    /// Shows the tooltip of `anchor` in the tooltip layer.
    pub fn show(self, ui: &Ui, anchor: &Response) {
        let ctx = ui.ctx();
        let id = anchor.id.with("tooltip");
        let now = ctx.input(|input| input.time);
        let mut memory: Memory = ctx.data(|data| data.get_temp(id)).unwrap_or_default();
        let wanted = self.wanted(ctx, anchor, &mut memory, now);
        if memory.hover_since.is_some() && !wanted {
            ctx.request_repaint_after_secs(secs(self.delay_ms));
        }
        let theme = Theme::get(ctx);
        let preset = Preset::Fade.under(theme.motion);
        let progress = ctx.animate_bool_with_time_and_easing(
            id.with("fade"),
            wanted,
            secs(durations::FADE_MS),
            standard,
        );
        let opacity = preset
            .frame(if wanted || progress > 0.0 {
                progress
            } else {
                0.0
            })
            .opacity;
        if opacity > 0.0 && self.enabled {
            memory.rect = Some(self.paint(
                ui,
                id,
                anchor.rect,
                memory.rect.filter(|_| !wanted),
                opacity,
                &theme,
            ));
        } else {
            memory.rect = None;
        }
        ctx.data_mut(|data| data.insert_temp(id, memory));
    }

    fn paint(
        &self,
        ui: &Ui,
        id: Id,
        anchor: Rect,
        kept: Option<Rect>,
        opacity: f32,
        theme: &Theme,
    ) -> Rect {
        let m = self.metrics;
        let palette = theme.palette;
        let padding = vec2(
            du(m.padding_x.or(dim::GUTTER)),
            du(m.padding_y.or(dim::PAD_TIGHT)),
        );
        let style = TextStyle::of(Type::Caption).metrics(m.font_size, m.line_height);
        let text = theme.rich(self.text, style, palette.text_primary);
        let galley = limited(
            ui,
            text,
            du(m.max_width.or(75.0)) - 2.0 * padding.x,
            MAX_LINES,
        );
        let size = galley.size() + 2.0 * padding;
        let rect = kept
            .unwrap_or_else(|| place(anchor, size, du(m.offset.or(1.5)), ui.ctx().content_rect()));
        let mut painter = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, id));
        painter.set_opacity(opacity);
        paint_raised_shadow(
            &painter,
            rect,
            m.shadow_blur.or(dim::RAISED_SHADOW),
            &palette,
        );
        painter.rect_filled(rect, 0.0, palette.surface_alt);
        paint_raised_outline(&painter, rect, &palette);
        painter.galley((rect.min + padding).round(), galley, palette.text_primary);
        rect
    }
}

#[cfg(test)]
mod tests;
