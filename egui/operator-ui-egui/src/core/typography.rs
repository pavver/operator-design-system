//! The type scale and font of `docs/foundations/typography.md`.

use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, RichText};
use operator_ui_tokens::{TypeStyle, typography as t};

use super::units::{Metric, tu};

/// Cascadia Code, unmodified (SIL Open Font License 1.1).
pub const CASCADIA_CODE: &[u8] =
    include_bytes!("../../../../web/operator-ui-demo/assets/fonts/CascadiaCode.ttf");

/// The weights in use besides the regular one of a style.
pub const REGULAR: u16 = 400;
pub const MEDIUM: u16 = 500;
pub const SEMIBOLD: u16 = 600;
pub const BOLD: u16 = 700;

/// A style of the type scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    AppTitle,
    ScreenTitle,
    SectionTitle,
    RowTitle,
    Body,
    BodySmall,
    Caption,
    Console,
}

impl Type {
    /// The token values in TU.
    pub const fn style(self) -> TypeStyle {
        match self {
            Type::AppTitle => t::APP_TITLE,
            Type::ScreenTitle => t::SCREEN_TITLE,
            Type::SectionTitle => t::SECTION_TITLE,
            Type::RowTitle => t::ROW_TITLE,
            Type::Body => t::BODY,
            Type::BodySmall => t::BODY_SMALL,
            Type::Caption => t::CAPTION,
            Type::Console => t::CONSOLE,
        }
    }

    /// Size in TU.
    pub const fn size(self) -> f32 {
        self.style().size
    }

    /// Line height in TU.
    pub const fn line(self) -> f32 {
        self.style().line
    }

    pub const fn weight(self) -> u16 {
        self.style().weight
    }
}

/// Text in points ready for egui: a size and line height in TU, a weight, a color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// Font size in TU.
    pub size: f32,
    /// Line height in TU.
    pub line: f32,
    pub weight: u16,
}

impl TextStyle {
    pub const fn of(kind: Type) -> Self {
        Self {
            size: kind.size(),
            line: kind.line(),
            weight: kind.weight(),
        }
    }

    pub const fn weight(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }

    /// The font size and line height props, in TU; unset keeps the size of the type role.
    pub fn metrics(self, size: Metric, line: Metric) -> Self {
        Self {
            size: size.or(self.size),
            line: line.or(self.line),
            ..self
        }
    }

    /// The text in this style at `text_scale`. Cascadia Code is variable, so the weight is real.
    pub fn rich(self, content: impl Into<String>, color: Color32, text_scale: f32) -> RichText {
        RichText::new(content)
            .font(FontId::monospace(tu(self.size, text_scale)))
            .line_height(Some(tu(self.line, text_scale)))
            .color(color)
            .variation("wght", f32::from(self.weight))
    }
}

/// Installs Cascadia Code first in both families; egui's own fonts stay behind it for scripts it
/// lacks.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let cascadia = FontData::from_static(CASCADIA_CODE);
    fonts
        .font_data
        .insert("cascadia-code".to_owned(), Arc::new(cascadia));
    for family in [FontFamily::Monospace, FontFamily::Proportional] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "cascadia-code".to_owned());
    }
    ctx.set_fonts(fonts);
}
