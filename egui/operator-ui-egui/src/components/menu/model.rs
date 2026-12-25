//! Pure types, metrics and keyboard navigation logic for [`Menu`](super::Menu).

use egui::{Pos2, Rect};

use crate::core::icon::Icon;
use crate::core::units::Metric;

/// One command or submenu entry in a [`Menu`](super::Menu).
#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub icon: Option<Icon>,
    /// Keyboard shortcut hint, for example `"Ctrl+C"`.
    pub shortcut: Option<String>,
    /// Destructive command shown in the error color.
    pub danger: bool,
    pub enabled: bool,
    /// Draws a divider above the item.
    pub separator: bool,
    /// Commands of a submenu; an item with children opens it instead of being selected.
    pub children: Vec<MenuItem>,
}

impl MenuItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            danger: false,
            enabled: true,
            separator: false,
            children: Vec::new(),
        }
    }

    /// Makes the item open a submenu with `items`.
    pub fn submenu(mut self, items: Vec<MenuItem>) -> Self {
        self.children = items;
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    pub fn separated(mut self) -> Self {
        self.separator = true;
        self
    }

    pub fn has_submenu(&self) -> bool {
        !self.children.is_empty()
    }
}

/// Where a [`Menu`](super::Menu) opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MenuAnchor {
    /// Under a control, aligned to its end edge.
    Below(Rect),
    /// At a pointer position (context menu).
    Point(Pos2),
    /// Beside an item (submenu).
    Side(Rect),
}

/// Metric props in DU and TU; unset keeps the design-system value.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuMetrics {
    pub min_width: Metric,
    pub max_width: Metric,
    pub viewport_margin: Metric,
    pub shadow_y: Metric,
    pub shadow_blur: Metric,
    pub gap: Metric,
    pub item_height: Metric,
    pub padding_end: Metric,
    pub padding_start: Metric,
    pub icon_size: Metric,
    pub shortcut_font_size: Metric,
    pub padding_y: Metric,
    pub header_padding_y: Metric,
    pub font_size: Metric,
    pub line_height: Metric,
    pub max_height: Metric,
}

/// Index of the first enabled item, if any.
pub fn first_enabled(items: &[MenuItem]) -> Option<usize> {
    items.iter().position(|item| item.enabled)
}

/// Steps from `current` by `delta` (`+1` down, `-1` up) across enabled items, wrapping around.
pub fn next_enabled(items: &[MenuItem], current: Option<usize>, delta: i32) -> Option<usize> {
    let enabled: Vec<usize> = items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| item.enabled.then_some(i))
        .collect();
    if enabled.is_empty() || delta == 0 {
        return current.filter(|&i| items.get(i).is_some_and(|item| item.enabled));
    }
    let pos = current.and_then(|cur| enabled.iter().position(|&i| i == cur));
    let len = enabled.len() as isize;
    let next = match pos {
        Some(i) => (i as isize + delta as isize).rem_euclid(len) as usize,
        None if delta > 0 => 0,
        None => (len - 1) as usize,
    };
    Some(enabled[next])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<MenuItem> {
        vec![
            MenuItem::new("a", "A").disabled(),
            MenuItem::new("b", "B"),
            MenuItem::new("c", "C").disabled(),
            MenuItem::new("d", "D"),
        ]
    }

    #[test]
    fn first_enabled_skips_disabled_items() {
        assert_eq!(first_enabled(&sample()), Some(1));
        assert_eq!(first_enabled(&[MenuItem::new("x", "X").disabled()]), None);
    }

    #[test]
    fn next_enabled_wraps_and_skips_disabled_items() {
        let items = sample();
        assert_eq!(next_enabled(&items, None, 1), Some(1));
        assert_eq!(next_enabled(&items, None, -1), Some(3));
        assert_eq!(next_enabled(&items, Some(1), 1), Some(3));
        assert_eq!(next_enabled(&items, Some(3), 1), Some(1));
        assert_eq!(next_enabled(&items, Some(1), -1), Some(3));
        assert_eq!(next_enabled(&items, Some(1), 0), Some(1));
        assert_eq!(next_enabled(&items, Some(0), 0), None);
        assert_eq!(
            next_enabled(&[MenuItem::new("x", "X").disabled()], None, 1),
            None
        );
    }
}
