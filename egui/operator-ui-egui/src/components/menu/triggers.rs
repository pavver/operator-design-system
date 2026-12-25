//! Triggers that open a [`Menu`]: [`MenuButton`] (overflow button) and [`ContextMenu`] (right-click area).

use std::hash::Hash;

use egui::{Id, IdSalt, Pos2, Response, Sense, Ui};

use crate::components::icon_button::{IconButton, IconButtonMetrics};
use crate::core::button::ButtonProps;
use crate::core::icon::{Icon, icons};
use crate::core::state::ControlState;
use crate::core::theme::Theme;
use crate::core::units::Metric;

use super::Menu;
use super::model::{MenuAnchor, MenuItem, MenuMetrics};

/// Icon button that opens a [`Menu`] under itself; the overflow (⋮) menu.
pub struct MenuButton<'a> {
    id_salt: IdSalt,
    items: &'a [MenuItem],
    icon: Option<Icon>,
    label: Option<&'a str>,
    size: Metric,
    metrics: MenuMetrics,
}

impl<'a> MenuButton<'a> {
    pub fn new(id_salt: impl Hash + std::fmt::Debug, items: &'a [MenuItem]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            items,
            icon: None,
            label: None,
            size: Metric::UNSET,
            metrics: MenuMetrics::default(),
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Button size in DU (default `row_compact`, `8 DU`).
    pub fn size(mut self, size: Metric) -> Self {
        self.size = size;
        self
    }

    pub fn metrics(mut self, metrics: MenuMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// Draws the trigger button and its menu. Returns the selected command id, if any.
    pub fn show(self, ui: &mut Ui) -> Option<String> {
        let ctx = ui.ctx().clone();
        let theme = Theme::get(&ctx);
        let id = Id::unique(("operator-menu-button", self.id_salt));
        let mut open = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        let label = theme.text(self.label, "menu.more-actions");
        let icon = theme.icon(self.icon, "menu.more", Icon::system(&icons::MORE_VERT));

        let mut btn = IconButton::new(icon, &label).metrics(IconButtonMetrics {
            size: self.size,
            icon_size: Metric::UNSET,
        });
        if open {
            btn = btn.state(ControlState::Selected);
        }
        let response = btn.show(ui);
        if response.clicked() {
            open = !open;
        }
        let selected = Menu::new(id.with("menu"), self.items)
            .anchor(MenuAnchor::Below(response.rect))
            .label(&label)
            .metrics(self.metrics)
            .show(&ctx, &mut open);
        ctx.data_mut(|d| d.insert_temp(id, open));
        selected
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ContextState {
    open: bool,
    point: Pos2,
}

/// Area that opens a [`Menu`] at the pointer on right-click.
pub struct ContextMenu<'a> {
    id_salt: IdSalt,
    items: &'a [MenuItem],
    label: Option<&'a str>,
    metrics: MenuMetrics,
}

impl<'a> ContextMenu<'a> {
    pub fn new(id_salt: impl Hash + std::fmt::Debug, items: &'a [MenuItem]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            items,
            label: None,
            metrics: MenuMetrics::default(),
        }
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn metrics(mut self, metrics: MenuMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// Wraps `content` in a context-menu area and returns the selected command id, if any.
    pub fn show(self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) -> Option<String> {
        let inner = ui.scope(content);
        let response = ui.interact(
            inner.response.rect,
            Id::unique(("operator-context-area", self.id_salt)),
            Sense::click(),
        );
        self.show_for(ui, &response)
    }

    /// Attaches a context menu to an existing widget `response`.
    pub fn show_for(self, ui: &Ui, response: &Response) -> Option<String> {
        let ctx = ui.ctx();
        let theme = Theme::get(ctx);
        let id = Id::unique(("operator-context-menu", self.id_salt));
        let mut state = ctx
            .data(|d| d.get_temp::<ContextState>(id))
            .unwrap_or_default();
        if response.secondary_clicked() {
            state.point = response
                .interact_pointer_pos()
                .unwrap_or_else(|| response.rect.center());
            state.open = true;
        }
        let label = theme.text(self.label, "menu.context");
        let selected = Menu::new(id.with("menu"), self.items)
            .anchor(MenuAnchor::Point(state.point))
            .label(&label)
            .metrics(self.metrics)
            .show(ctx, &mut state.open);
        ctx.data_mut(|d| d.insert_temp(id, state));
        selected
    }
}
