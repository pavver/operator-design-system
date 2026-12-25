//! [`Surface`]: the place one control paints into, passed whole to the shared paint helpers.

use egui::{Painter, Rect, Response, Ui};

use super::palette::Palette;

/// A control's frame: its `ui`, the painter it draws with, its rectangle, its response and the
/// palette of the theme.
#[derive(Clone, Copy)]
pub struct Surface<'a> {
    pub ui: &'a Ui,
    pub painter: &'a Painter,
    pub rect: Rect,
    pub response: &'a Response,
    pub palette: &'a Palette,
}
