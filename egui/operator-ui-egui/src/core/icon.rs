//! The `Icon` primitive (`docs/components/primitives.md`): single-color icons from `tokens/icons`,
//! rasterized once per pixel size and tinted with the content color.

use egui::{
    Color32, ColorImage, Context, Id, Pos2, Rect, TextureHandle, TextureOptions, Ui, pos2, vec2,
};
pub use operator_ui_tokens::icons;
use std::collections::HashMap;

/// An icon: one of the design-system set, or an application's own single-color SVG.
///
/// A custom icon is made only through [`Icon::custom`], which checks its SVG once, so every icon
/// can be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icon(Source);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    System(&'static operator_ui_tokens::Icon),
    Custom(&'static str, &'static str),
}

/// Why a custom icon was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconError {
    pub name: &'static str,
    pub reason: String,
}

impl std::fmt::Display for IconError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "icon {}: {}", self.name, self.reason)
    }
}

impl std::error::Error for IconError {}

impl From<&'static operator_ui_tokens::Icon> for Icon {
    fn from(icon: &'static operator_ui_tokens::Icon) -> Self {
        Self(Source::System(icon))
    }
}

impl Icon {
    /// A design-system icon from `tokens/icons`.
    pub const fn system(icon: &'static operator_ui_tokens::Icon) -> Self {
        Self(Source::System(icon))
    }

    /// An application's own single-color SVG icon; `name` must be unique among custom icons.
    pub fn custom(name: &'static str, svg: &'static str) -> Result<Self, IconError> {
        let icon = Self(Source::Custom(name, svg));
        rasterize(&icon.svg(), 1, 1)
            .map(|_| icon)
            .map_err(|reason| IconError { name, reason })
    }

    pub fn name(self) -> &'static str {
        match self.0 {
            Source::System(icon) => icon.name,
            Source::Custom(name, _) => name,
        }
    }

    /// The icon as an SVG document filled in white, so that a tint gives it any color.
    pub fn svg(self) -> String {
        match self.0 {
            Source::System(icon) => {
                let paths: String = icon
                    .paths
                    .iter()
                    .map(|path| format!("<path d=\"{path}\"/>"))
                    .collect();
                format!(
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{}\" fill=\"#ffffff\">{paths}</svg>",
                    icon.view_box
                )
            }
            Source::Custom(_, svg) => svg.replacen("<svg ", "<svg fill=\"#ffffff\" ", 1),
        }
    }
}

/// Renders an SVG document into `width` × `height` pixels, keeping its aspect ratio.
pub fn rasterize(svg: &str, width: u32, height: u32) -> Result<ColorImage, String> {
    let tree = resvg::usvg::Tree::from_data(
        svg.as_bytes(),
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )
    .map_err(|error| error.to_string())?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width.max(1), height.max(1))
        .ok_or_else(|| format!("no pixmap of {width} x {height}"))?;
    let source = tree.size();
    let scale = (width as f32 / source.width()).min(height as f32 / source.height());
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    let size = [pixmap.width() as usize, pixmap.height() as usize];
    Ok(ColorImage::from_rgba_premultiplied(size, pixmap.data()))
}

/// Textures by icon name and pixel size. A texture that could not be made is kept as `None`:
/// that happens only past the size a pixmap can hold, since every icon's SVG has been checked.
#[derive(Clone, Default)]
struct Textures(HashMap<(&'static str, u32), Option<TextureHandle>>);

fn textures_id() -> Id {
    Id::unique("operator-ui-egui icons")
}

fn texture(ctx: &Context, icon: Icon, pixels: u32) -> Option<TextureHandle> {
    let key = (icon.name(), pixels);
    let cached = ctx.data(|data| {
        data.get_temp::<Textures>(textures_id())
            .and_then(|textures| textures.0.get(&key).cloned())
    });
    if let Some(found) = cached {
        return found;
    }
    // The SVG was checked when the icon was made, so only a size past what a pixmap can hold
    // fails here, and an icon that large is not drawn. The failure is cached under its key, so
    // it is logged once.
    let made = match rasterize(&icon.svg(), pixels, pixels) {
        Ok(image) => Some(ctx.load_texture(
            format!("icon {} {pixels}", icon.name()),
            image,
            TextureOptions::LINEAR,
        )),
        Err(error) => {
            log::warn!(
                "icon `{}` at {pixels} px is not drawn: {error}",
                icon.name()
            );
            None
        }
    };
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<Textures>(textures_id())
            .0
            .insert(key, made.clone());
    });
    made
}

/// Paints `icon` centered on `center`, `size` points on a side, in `color`.
pub fn paint_icon(ui: &Ui, icon: Icon, center: Pos2, size: f32, color: Color32) {
    if color.a() == 0 || size <= 0.0 {
        return;
    }
    let pixels = (size * ui.ctx().pixels_per_point()).round().max(1.0) as u32;
    if let Some(texture) = texture(ui.ctx(), icon, pixels) {
        let rect = Rect::from_center_size(center, vec2(size, size));
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(texture.id(), rect, uv, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::test_log;

    #[test]
    fn an_icon_too_large_to_draw_is_logged_once() {
        test_log::install();
        let ctx = Context::default();
        let icon = Icon::system(&icons::LOCK);
        let pixels = 600_000_000;
        assert!(texture(&ctx, icon, pixels).is_none());
        assert!(texture(&ctx, icon, pixels).is_none());
        assert_eq!(test_log::count("icon `lock` at 600000000 px"), 1);
    }

    #[test]
    fn the_icons_the_components_use_draw_something() {
        for icon in [
            &icons::CHECK,
            &icons::CLOSE,
            &icons::INFO,
            &icons::ERROR,
            &icons::WARNING,
            &icons::CHECK_CIRCLE,
            &icons::LIGHT_MODE,
            &icons::DARK_MODE,
        ] {
            let image = rasterize(&Icon::system(icon).svg(), 32, 32);
            let inked = image.is_ok_and(|image| image.pixels().iter().any(|pixel| pixel.a() > 0));
            assert!(inked, "{} is empty", icon.name);
        }
    }

    #[test]
    fn a_broken_custom_icon_is_refused_where_it_enters() {
        assert!(Icon::custom("broken", "<svg").is_err());
        let square = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 2 2\"><rect width=\"2\" height=\"2\"/></svg>";
        assert_eq!(Icon::custom("square", square).map(Icon::name), Ok("square"));
    }
}
