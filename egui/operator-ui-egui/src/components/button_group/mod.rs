//! `ButtonGroup` (`docs/components/button-group.md`): joins ActionButtons and IconButtons with
//! shared borders, one size, one `enabled` and an exclusive lock.

use std::hash::Hash;

use egui::{IdSalt, Layout, Response, Role, Sense, Ui, WidgetInfo};

use crate::core::group::GroupScope;
use crate::core::theme::Theme;
use crate::core::units::{BORDER, Metric, du};

/// The change of `docs/changes/button-group/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-06-2010-equal-sizes";

pub struct ButtonGroup<'a> {
    id_salt: IdSalt,
    vertical: bool,
    spread: bool,
    label: Option<&'a str>,
    gap: Metric,
    enabled: bool,
    exclusive: bool,
}

/// What a group measured last frame, to size its buttons this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Measured {
    /// The tallest button of a row, or the widest of a column.
    across: f32,
    members: usize,
}

impl<'a> ButtonGroup<'a> {
    pub fn new(id_salt: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            vertical: false,
            spread: false,
            label: None,
            gap: Metric::UNSET,
            enabled: true,
            exclusive: true,
        }
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Every button takes an equal share of the full width.
    pub fn spread(mut self, spread: bool) -> Self {
        self.spread = spread;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Gap between the buttons in DU; unset joins them with shared borders.
    pub fn gap(mut self, gap: impl Into<Metric>) -> Self {
        self.gap = gap.into();
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// With `true` (the default) the others wait while one button runs its action.
    pub fn exclusive(mut self, exclusive: bool) -> Self {
        self.exclusive = exclusive;
        self
    }

    pub fn show(self, ui: &mut Ui, buttons: impl FnOnce(&mut Ui)) -> Response {
        let ctx = ui.ctx().clone();
        let group = ui.make_persistent_id(self.id_salt);
        let measured: Measured = ctx.data(|data| data.get_temp(group)).unwrap_or_default();
        let busy = GroupScope::take_busy(&ctx, group);
        GroupScope::take_members(&ctx, group);
        let spacing = if self.gap.is_set() {
            du(self.gap.or(0.0))
        } else {
            -BORDER
        };
        let available = ui.available_width();
        let known = |value: f32| (value > 0.0).then_some(value);
        let spread_width = (measured.members > 0).then(|| {
            (available - spacing * (measured.members as f32 - 1.0)) / measured.members as f32
        });
        let scope = GroupScope {
            group,
            enabled: self.enabled,
            exclusive: self.exclusive,
            busy: busy.filter(|_| self.exclusive),
            height: if self.vertical {
                None
            } else {
                known(measured.across)
            },
            width: match (self.vertical, self.spread) {
                (true, _) => Some(available),
                (false, true) => spread_width,
                (false, false) => None,
            },
        };
        let outer = GroupScope::enter(&ctx, Some(scope));
        let layout = if self.vertical {
            Layout::top_down(egui::Align::Min)
        } else {
            Layout::left_to_right(egui::Align::Min)
        };
        let inner = ui.with_layout(layout, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(spacing, spacing);
            buttons(ui);
        });
        GroupScope::enter(&ctx, outer);
        let rect = inner.response.rect;
        let members = GroupScope::take_members(&ctx, group);
        let across = if self.vertical {
            rect.width()
        } else {
            rect.height()
        };
        ctx.data_mut(|data| {
            data.insert_temp(
                group,
                Measured {
                    across: across.max(measured.across),
                    members,
                },
            )
        });
        if members != measured.members {
            ctx.request_discard("button group measured its buttons");
        }
        let theme = Theme::get(&ctx);
        let label = theme.text(self.label, "button-group.label");
        let response = ui.interact(rect, group.with("group"), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Group, self.enabled, &label));
        response
    }
}

#[cfg(test)]
mod tests;
