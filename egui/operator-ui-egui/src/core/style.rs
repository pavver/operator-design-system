//! [`apply`]: installs a theme and styles what egui draws itself (panels, text edits, scroll bars,
//! egui's own tooltips) from the palette.

use egui::{Context, CornerRadius, FontId, Margin, Stroke, TextStyle, style::ScrollStyle};

use super::motion::durations;
use super::theme::Theme;
use super::typography::Type;
use super::units::{BORDER, dim, du, secs};

/// Installs `theme` for every component and styles egui's own widgets to match.
///
/// Call it once at start and again whenever the theme changes; call
/// [`install_fonts`](crate::install_fonts) once as well.
pub fn apply(ctx: &Context, theme: &Theme) {
    let palette = theme.palette;
    let size = |kind: Type| theme.tu(kind.size());
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::monospace(size(Type::AppTitle))),
            (TextStyle::Body, FontId::monospace(size(Type::Body))),
            (TextStyle::Button, FontId::monospace(size(Type::Body))),
            (TextStyle::Small, FontId::monospace(size(Type::Caption))),
            (TextStyle::Monospace, FontId::monospace(size(Type::Console))),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(du(dim::GUTTER), du(dim::GUTTER));
        style.spacing.interact_size.y = du(dim::ROW_STANDARD);
        style.spacing.menu_margin =
            Margin::symmetric(du(dim::GUTTER) as i8, du(dim::PAD_TIGHT) as i8);
        style.spacing.scroll = ScrollStyle {
            bar_width: du(dim::GUTTER),
            floating_width: du(dim::PAD_TIGHT),
            ..ScrollStyle::floating()
        };
        style.interaction.tooltip_delay = secs(durations::TOOLTIP_SHOW_DELAY_MS);
        style.animation_time = secs(durations::STATE_COLOR_MS);

        let visuals = &mut style.visuals;
        visuals.dark_mode = palette.dark;
        visuals.panel_fill = palette.background;
        visuals.window_fill = palette.surface;
        visuals.faint_bg_color = palette.surface_alt;
        visuals.extreme_bg_color = palette.surface_alt;
        visuals.text_edit_bg_color = Some(palette.surface);
        visuals.hyperlink_color = palette.accent;
        visuals.warn_fg_color = palette.warning;
        visuals.error_fg_color = palette.error;
        visuals.override_text_color = Some(palette.text_primary);
        visuals.text_cursor.stroke = Stroke::new(du(dim::GAP_MICRO), palette.accent);
        visuals.window_corner_radius = CornerRadius::ZERO;
        visuals.menu_corner_radius = CornerRadius::ZERO;
        visuals.window_stroke = Stroke::new(BORDER, palette.accent);
        visuals.selection.bg_fill = palette.selection;
        visuals.selection.stroke = Stroke::new(BORDER, palette.accent);
        for widget in [
            &mut visuals.widgets.noninteractive,
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.bg_stroke = Stroke::new(BORDER, palette.border);
            widget.fg_stroke = Stroke::new(BORDER, palette.text_primary);
            widget.corner_radius = CornerRadius::ZERO;
            widget.expansion = 0.0;
        }
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(BORDER, palette.divider);
        visuals.widgets.inactive.bg_fill = palette.surface;
        visuals.widgets.inactive.weak_bg_fill = palette.surface;
        visuals.widgets.hovered.bg_fill = palette.hover;
        visuals.widgets.hovered.weak_bg_fill = palette.hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(BORDER, palette.border_strong);
        visuals.widgets.active.bg_fill = palette.pressed;
        visuals.widgets.active.weak_bg_fill = palette.pressed;
        visuals.widgets.active.bg_stroke = Stroke::new(BORDER, palette.accent);
    });
    theme.clone().store(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_installs_the_theme_and_egui_visuals() {
        let ctx = Context::default();
        let theme = Theme::operator(false);
        apply(&ctx, &theme);
        assert!(!Theme::get(&ctx).palette.dark);
        assert_eq!(
            ctx.global_style().visuals.panel_fill,
            theme.palette.background
        );
    }
}
