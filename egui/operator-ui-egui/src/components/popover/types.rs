//! Public types for [`Popover`](super::Popover): anchors, placements, limits, transitions and metrics.

use egui::{Id, Pos2, Rect, Vec2};

use crate::core::motion::{Preset, durations};
use crate::core::units::Metric;

/// What a [`Popover`](super::Popover) is attached to, in screen coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PopoverAnchor {
    /// An element's bounding box.
    Rect(Rect),
    /// A pointer position.
    Point(Pos2),
}

impl PopoverAnchor {
    /// The bounding box of the anchor (zero-sized for a point).
    pub fn rect(self) -> Rect {
        match self {
            Self::Rect(rect) => rect,
            Self::Point(pos) => Rect::from_min_size(pos, Vec2::ZERO),
        }
    }

    /// True when `pos` lies inside an element anchor.
    pub fn contains(self, pos: Pos2) -> bool {
        match self {
            Self::Rect(rect) => rect.contains(pos),
            Self::Point(_) => false,
        }
    }
}

/// Preferred side of the anchor for a layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerSide {
    Above,
    #[default]
    Below,
    Left,
    Right,
}

impl LayerSide {
    pub(super) const fn vertical(self) -> bool {
        matches!(self, Self::Above | Self::Below)
    }

    pub(super) const fn fallback_order(self) -> &'static [Self] {
        match self {
            Self::Above => &[Self::Above, Self::Below],
            Self::Below => &[Self::Below, Self::Above],
            Self::Left => &[Self::Left, Self::Right, Self::Below, Self::Above],
            Self::Right => &[Self::Right, Self::Left, Self::Below, Self::Above],
        }
    }
}

/// Preferred alignment of a layer across its side of the anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerAlign {
    Start,
    #[default]
    Center,
    End,
}

/// Where a [`Popover`](super::Popover) opens relative to its anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Placement {
    /// Below, aligned to the start edge; flips above without room.
    #[default]
    BelowStart,
    /// Below, aligned to the end edge; flips above without room.
    BelowEnd,
    /// Below with the anchor's width (lists of a field); flips above without room.
    BelowStretch,
    /// Centered above; flips below without room.
    Above,
    /// Centered below; flips above without room.
    Below,
    /// On a preferred side with a preferred alignment; flips and shifts to stay on screen.
    Side(LayerSide, LayerAlign),
    /// At the anchor point (context menus); shifted inside the viewport.
    AtPoint,
    /// Beside the anchor, top edges aligned, to the right or else to the left (submenus).
    SideStart,
}

/// Size limits a placement applies when the layer does not fit the viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatLimit {
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
}

/// Result of placing a floating layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub rect: Rect,
    pub limit: FloatLimit,
    /// Width forced by `BelowStretch`, clamped to the viewport.
    pub forced_width: Option<f32>,
}

/// The side a sliding transition moves away from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransitionSide {
    #[default]
    Top,
    Bottom,
    Start,
    End,
}

/// An enter or exit transition for a floating layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transition {
    pub preset: Preset,
    pub duration_ms: u32,
}

impl Default for Transition {
    fn default() -> Self {
        Self::fade(durations::FADE_MS)
    }
}

impl Transition {
    pub const NONE: Self = Self {
        preset: Preset::None,
        duration_ms: 0,
    };

    pub const fn new(preset: Preset, duration_ms: u32) -> Self {
        Self {
            preset,
            duration_ms,
        }
    }

    pub const fn fade(duration_ms: u32) -> Self {
        Self::new(Preset::Fade, duration_ms)
    }

    pub const fn grow(duration_ms: u32) -> Self {
        Self::new(Preset::Grow, duration_ms)
    }
}

/// Metric props in DU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct PopoverMetrics {
    pub offset_x: Metric,
    pub offset_y: Metric,
    pub gap: Metric,
    pub shadow_y: Metric,
    pub shadow_blur: Metric,
}

/// Shared layer link and transition configuration reused by components built on [`Popover`](super::Popover).
#[derive(Clone, Copy, Debug, Default)]
pub struct LayerLink {
    pub parent_layer: Option<Id>,
    pub enter: Transition,
    pub exit: Option<Transition>,
}

impl LayerLink {
    pub const fn with_enter(enter: Transition) -> Self {
        Self {
            parent_layer: None,
            enter,
            exit: None,
        }
    }

    pub fn apply<'a>(self, mut popover: super::Popover<'a>) -> super::Popover<'a> {
        popover.link = self;
        popover
    }
}

/// Result returned while a [`Popover`](super::Popover) is visible (open or playing its exit transition).
#[derive(Clone, Copy, Debug)]
pub struct PopoverResponse<R> {
    pub inner: R,
    pub rect: Rect,
    pub layer_id: Id,
    /// True on the first placed frame after opening.
    pub just_placed: bool,
    /// True when the popover is playing its exit transition.
    pub closing: bool,
}
