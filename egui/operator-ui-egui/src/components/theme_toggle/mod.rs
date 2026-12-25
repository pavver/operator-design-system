//! `ThemeToggle` (`docs/components/theme-toggle.md`): the day and night switch.

mod art;

use egui::{
    Color32, CursorIcon, Rect, Response, Role, Sense, Stroke, StrokeKind, TextureHandle,
    TextureOptions, Ui, WidgetInfo, pos2, vec2,
};

use crate::core::border::paint_focus_ring;
use crate::core::icon::rasterize;
use crate::core::motion::{cubic_bezier, smooth, standard};
use crate::core::palette::{mix, tint};
use crate::core::press::paint_ripple;
use crate::core::surface::Surface;
use crate::core::theme::Theme;
use crate::core::units::{BORDER, Metric, du, secs};

/// The change of `docs/changes/theme-toggle/` this implementation is brought up to.
pub const SYNCED_TO: &str =
    "2026-11-21-1841-customization-hooks-class-style-metric-props-width-height";

/// Every part moves this long ...
const MOVE_MS: u32 = 450;
/// ... and the sky changes color this long.
const SKY_MS: u32 = 400;

/// The overshooting curve of the original toggle.
fn overshoot(t: f32) -> f32 {
    cubic_bezier(0.4, -0.2, 0.4, 1.2, t)
}

/// Metric props in DU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct ThemeToggleMetrics {
    pub width: Metric,
    pub height: Metric,
}

pub struct ThemeToggle<'a> {
    dark: &'a mut bool,
    label: Option<&'a str>,
    metrics: ThemeToggleMetrics,
}

/// The rasterized picture, kept while the animation stands still.
#[derive(Clone)]
struct Picture {
    svg: String,
    pixels: [u32; 2],
    texture: Option<TextureHandle>,
}

impl Picture {
    /// The picture kept under `key` while `svg` and `pixels` stay the same, else a new one.
    fn cached(ctx: &egui::Context, key: egui::Id, svg: String, pixels: [u32; 2]) -> Self {
        let kept: Option<Picture> = ctx.data(|data| data.get_temp(key));
        let failed_before = kept
            .as_ref()
            .is_some_and(|kept| kept.texture.is_none() && kept.pixels == pixels);
        if let Some(picture) = kept.filter(|kept| kept.svg == svg && kept.pixels == pixels) {
            return picture;
        }
        // The SVG is built here from fixed parts and numbers, so it always parses; only a size
        // past what a pixmap holds fails, and then nothing is drawn. The failure depends on the
        // size alone, so it is logged once per size.
        let texture = match rasterize(&svg, pixels[0], pixels[1]) {
            Ok(image) => Some(ctx.load_texture("theme toggle", image, TextureOptions::LINEAR)),
            Err(error) => {
                if !failed_before {
                    log::warn!("theme toggle at {pixels:?} px is not drawn: {error}");
                }
                None
            }
        };
        Self {
            svg,
            pixels,
            texture,
        }
    }
}

impl<'a> ThemeToggle<'a> {
    pub fn new(dark: &'a mut bool) -> Self {
        Self {
            dark,
            label: None,
            metrics: ThemeToggleMetrics::default(),
        }
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn metrics(mut self, metrics: ThemeToggleMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// Draws the toggle; a click flips `dark` at once and marks the response changed.
    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let palette = theme.palette;
        let size = vec2(
            du(self.metrics.width.or(17.0)),
            du(self.metrics.height.or(7.5)),
        );
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
        if response.clicked() {
            *self.dark = !*self.dark;
            response.mark_changed();
        }
        let dark = *self.dark;
        let label = theme.text(self.label, "theme-toggle.label");
        response.widget_info(|| WidgetInfo::selected(Role::Switch, true, dark, &label));
        let ctx = ui.ctx().clone();
        let id = response.id;
        let travel = ctx.animate_bool_with_time_and_easing(
            id.with("travel"),
            dark,
            secs(MOVE_MS),
            overshoot,
        );
        let sky =
            ctx.animate_bool_with_time_and_easing(id.with("sky"), dark, secs(SKY_MS), standard);
        let body =
            ctx.animate_bool_with_time_and_easing(id.with("body"), dark, secs(MOVE_MS), smooth);
        let colors = [
            mix(palette.toggle_day_sky, palette.toggle_night_sky, sky),
            mix(palette.toggle_sun, palette.toggle_moon, body),
        ];
        let svg = art::toggle_svg(
            size.x,
            size.y,
            travel,
            colors,
            travel.clamp(0.0, 1.0),
            &palette,
        );
        let ppp = ctx.pixels_per_point();
        let pixels = [(size.x * ppp).round() as u32, (size.y * ppp).round() as u32];
        let key = id.with("picture");
        let picture = Picture::cached(&ctx, key, svg, pixels);
        let painter = ui.painter().clone();
        if let Some(texture) = &picture.texture {
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture.id(), rect, uv, Color32::WHITE);
        }
        ctx.data_mut(|data| data.insert_temp(key, picture));
        let surface = Surface {
            ui,
            painter: &painter,
            rect,
            response: &response,
            palette: &palette,
        };
        paint_ripple(surface, true);
        let outline = if response.is_pointer_button_down_on() {
            palette.border_strong
        } else {
            tint(palette.border, 0.5)
        };
        painter.rect_stroke(
            rect,
            size.y / 2.0,
            Stroke::new(BORDER, outline),
            StrokeKind::Inside,
        );
        if response.has_focus() {
            paint_focus_ring(&painter, rect, &palette);
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::core::test_log;

    #[test]
    fn a_picture_too_large_to_draw_is_logged_once_per_size() {
        test_log::install();
        let ctx = egui::Context::default();
        let key = egui::Id::unique("too large");
        let pixels = [600_000_001, 10];
        for frame in 0..3 {
            let picture = Picture::cached(&ctx, key, format!("<svg>{frame}</svg>"), pixels);
            assert!(picture.texture.is_none());
            ctx.data_mut(|data| data.insert_temp(key, picture));
        }
        assert_eq!(test_log::count("[600000001, 10]"), 1);
    }

    #[test]
    fn the_picture_is_valid_svg_in_both_modes() {
        let palette = crate::DARK;
        for night in [0.0, 1.0] {
            let svg = art::toggle_svg(
                68.0,
                30.0,
                night,
                [palette.toggle_day_sky, palette.toggle_sun],
                night,
                &palette,
            );
            assert!(rasterize(&svg, 68, 30).is_ok());
        }
    }

    #[test]
    fn a_click_flips_the_mode_at_once() {
        let mut harness = Harness::new_ui_state(
            |ui, dark: &mut bool| {
                ThemeToggle::new(dark).show(ui);
            },
            false,
        );
        harness.run_steps(1);
        harness.get_by_label("Dark mode").click();
        harness.run_steps(1);
        assert!(*harness.state());
    }
}
