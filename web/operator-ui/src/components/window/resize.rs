//! Resize edges of a Window and the geometry they produce.

/// Edge or corner of a [`Window`](super::Window) that the pointer grabbed to resize it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeEdge {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl ResizeEdge {
    /// Every edge, sides first, so the corners are drawn above the sides.
    pub const ALL: [Self; 8] = [
        Self::Top,
        Self::Bottom,
        Self::Left,
        Self::Right,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    /// Value of the `data-edge` attribute of the resize zone.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
            Self::TopLeft => "top-left",
            Self::TopRight => "top-right",
            Self::BottomLeft => "bottom-left",
            Self::BottomRight => "bottom-right",
        }
    }

    fn moves_left(self) -> bool {
        matches!(self, Self::Left | Self::TopLeft | Self::BottomLeft)
    }

    fn moves_right(self) -> bool {
        matches!(self, Self::Right | Self::TopRight | Self::BottomRight)
    }

    fn moves_top(self) -> bool {
        matches!(self, Self::Top | Self::TopLeft | Self::TopRight)
    }

    fn moves_bottom(self) -> bool {
        matches!(self, Self::Bottom | Self::BottomLeft | Self::BottomRight)
    }

    /// Geometry after the pointer moved by `dx`, `dy` from where the resize started.
    ///
    /// The grabbed edges follow the pointer and the opposite edges stay in place.
    /// The size never goes below `min_width` and `min_height`: a left or top edge then stops
    /// instead of pushing the window.
    pub fn resize(
        self,
        start: WindowRect,
        dx: f64,
        dy: f64,
        min_width: f64,
        min_height: f64,
    ) -> WindowRect {
        let mut rect = start;
        if self.moves_right() {
            rect.width = (start.width + dx).max(min_width);
        }
        if self.moves_left() {
            rect.width = (start.width - dx).max(min_width);
            rect.x = start.x + start.width - rect.width;
        }
        if self.moves_bottom() {
            rect.height = (start.height + dy).max(min_height);
        }
        if self.moves_top() {
            rect.height = (start.height - dy).max(min_height);
            rect.y = start.y + start.height - rect.height;
        }
        rect
    }
}

/// Position and size of a window in pixels, relative to its container.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Minimum width and height of the `.op-window` that contains `el`, in pixels.
///
/// Reads the computed `min-width` and `min-height`, which come from the `min_width` and
/// `min_height` metric props; returns zero when no window or style is found.
pub fn window_min_size(el: &web_sys::Element) -> (f64, f64) {
    let px = |value: String| value.trim_end_matches("px").parse::<f64>().unwrap_or(0.0);
    el.closest(".op-window")
        .ok()
        .flatten()
        .and_then(|window| {
            web_sys::window()?
                .get_computed_style(&window)
                .ok()
                .flatten()
        })
        .map_or((0.0, 0.0), |style| {
            (
                px(style.get_property_value("min-width").unwrap_or_default()),
                px(style.get_property_value("min-height").unwrap_or_default()),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: WindowRect = WindowRect {
        x: 100.0,
        y: 50.0,
        width: 300.0,
        height: 200.0,
    };

    #[test]
    fn opposite_edges_stay_in_place() {
        let r = ResizeEdge::BottomRight.resize(START, 40.0, 30.0, 0.0, 0.0);
        assert_eq!(
            r,
            WindowRect {
                x: 100.0,
                y: 50.0,
                width: 340.0,
                height: 230.0
            }
        );
        let r = ResizeEdge::TopLeft.resize(START, 40.0, 30.0, 0.0, 0.0);
        assert_eq!(
            r,
            WindowRect {
                x: 140.0,
                y: 80.0,
                width: 260.0,
                height: 170.0
            }
        );
        let r = ResizeEdge::Right.resize(START, 40.0, 30.0, 0.0, 0.0);
        assert_eq!(
            r,
            WindowRect {
                x: 100.0,
                y: 50.0,
                width: 340.0,
                height: 200.0
            }
        );
        let r = ResizeEdge::Top.resize(START, 40.0, -30.0, 0.0, 0.0);
        assert_eq!(
            r,
            WindowRect {
                x: 100.0,
                y: 20.0,
                width: 300.0,
                height: 230.0
            }
        );
    }

    #[test]
    fn minimum_size_stops_the_edge_instead_of_moving_the_window() {
        let r = ResizeEdge::Left.resize(START, 280.0, 0.0, 120.0, 80.0);
        assert_eq!(r.width, 120.0);
        assert_eq!(r.x + r.width, START.x + START.width);
        let r = ResizeEdge::BottomRight.resize(START, -500.0, -500.0, 120.0, 80.0);
        assert_eq!((r.x, r.y, r.width, r.height), (100.0, 50.0, 120.0, 80.0));
    }

    #[test]
    fn edge_names_are_unique() {
        let mut names: Vec<_> = ResizeEdge::ALL.iter().map(|e| e.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ResizeEdge::ALL.len());
    }
}
