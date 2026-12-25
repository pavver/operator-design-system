//! `Menu` (`docs/components/menu.md`): floating list of commands with icons, shortcuts,
//! separators, disabled items, nested submenus, [`MenuButton`] and [`ContextMenu`].

mod body;
mod keys;
pub mod model;
mod rows;
mod submenu;
mod triggers;

use std::hash::Hash;

use egui::{Context, Id, IdSalt, Rect, Role, Ui};

use crate::components::popover::{
    LayerLink, Placement, Popover, PopoverAnchor, PopoverMetrics, Transition,
};
use crate::core::icon::{Icon, icons};
use crate::core::motion::durations;
use crate::core::theme::Theme;
use crate::core::units::{dim, du};

use body::{BodyCtx, OnceSlot, RenderOut, render_body};
use keys::{MenuMemory, handle_keys};
pub use model::{MenuAnchor, MenuItem, MenuMetrics, first_enabled, next_enabled};
use rows::OptionSlot;
use submenu::{SharedSlots, SubmenuConfig, UiSlot, show_submenu};
pub use triggers::{ContextMenu, MenuButton};

/// The change of `docs/changes/menu/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-04-2103-grow-transition";

/// Floating list of commands built on [`Popover`].
pub struct Menu<'a> {
    id_salt: IdSalt,
    items: &'a [MenuItem],
    anchor: MenuAnchor,
    label: Option<&'a str>,
    submenu_icon: Option<Icon>,
    metrics: MenuMetrics,
    link: LayerLink,
    hold_open: bool,
    header: Option<OnceSlot<'a>>,
    footer: Option<OnceSlot<'a>>,
    shared: SharedSlots<'a>,
}

impl<'a> Menu<'a> {
    pub fn new(id_salt: impl Hash + std::fmt::Debug, items: &'a [MenuItem]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            items,
            anchor: MenuAnchor::Point(egui::Pos2::ZERO),
            label: None,
            submenu_icon: None,
            metrics: MenuMetrics::default(),
            link: LayerLink::with_enter(Transition::grow(durations::FADE_MS)),
            hold_open: false,
            header: None,
            footer: None,
            shared: SharedSlots::default(),
        }
    }

    pub fn anchor(mut self, anchor: MenuAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn submenu_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.submenu_icon = Some(icon.into());
        self
    }

    pub fn metrics(mut self, metrics: MenuMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn parent_layer(mut self, id: Id) -> Self {
        self.link.parent_layer = Some(id);
        self
    }

    pub fn enter(mut self, transition: Transition) -> Self {
        self.link.enter = transition;
        self
    }

    pub fn exit(mut self, transition: Transition) -> Self {
        self.link.exit = Some(transition);
        self
    }

    /// While true, presses outside, Escape, scroll and resize do not close the menu.
    pub fn hold_open(mut self, hold: bool) -> Self {
        self.hold_open = hold;
        self
    }

    /// Root-only header above the items.
    pub fn header(mut self, slot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.header = Some(Box::new(slot));
        self
    }

    /// Root-only footer below the items.
    pub fn footer(mut self, slot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footer = Some(Box::new(slot));
        self
    }

    pub fn before_options(mut self, slot: UiSlot<'a>) -> Self {
        self.shared.before_options = Some(slot);
        self
    }

    pub fn after_options(mut self, slot: UiSlot<'a>) -> Self {
        self.shared.after_options = Some(slot);
        self
    }

    pub fn empty(mut self, slot: UiSlot<'a>) -> Self {
        self.shared.empty = Some(slot);
        self
    }

    pub fn option(mut self, slot: OptionSlot<'a>) -> Self {
        self.shared.option = Some(slot);
        self
    }

    /// Shows the menu while `open` is true (or exiting). Returns the picked command id, if any.
    pub fn show(mut self, ctx: &Context, open: &mut bool) -> Option<String> {
        let id = Id::unique(("operator-menu", self.id_salt));
        let mut memory = if *open {
            ctx.data(|d| d.get_temp::<MenuMemory>(id))
                .unwrap_or_default()
        } else {
            MenuMemory::default()
        };
        let theme = Theme::get(ctx);
        let label = theme.text(self.label, "menu.label");
        let submenu_icon = theme.icon(
            self.submenu_icon,
            "menu.submenu",
            Icon::system(&icons::CHEVRON_RIGHT),
        );
        let popover = self.build_popover(id, &label);
        let chrome = (self.header.take(), self.footer.take());
        let screen = ctx.content_rect();
        let max_h_pts = self.max_height_pts(screen);

        let mut picked = None;
        let mut item_rects = Vec::with_capacity(self.items.len());
        let response = popover.show(ctx, open, |ui, limit| {
            let mut out = RenderOut {
                memory: &mut memory,
                item_rects: &mut item_rects,
                picked: &mut picked,
            };
            let body = BodyCtx {
                id,
                items: self.items,
                metrics: self.metrics,
                is_root: self.link.parent_layer.is_none(),
                limit,
                screen_w: screen.width(),
                max_h_pts,
                submenu_icon,
                shared: self.shared,
                theme: &theme,
            };
            render_body(ui, body, chrome, &mut out);
        });

        let Some(popover_res) = response else {
            ctx.data_mut(|d| d.remove::<MenuMemory>(id));
            return picked;
        };
        if *open && !popover_res.closing {
            picked = picked.or_else(|| {
                let drive = DriveCtx {
                    id,
                    layer_id: popover_res.layer_id,
                    just_placed: popover_res.just_placed,
                    item_rects: &item_rects,
                };
                self.drive_open(ctx, drive, open, &mut memory)
            });
        }
        if picked.is_some() {
            *open = false;
            memory = MenuMemory::default();
        }
        ctx.data_mut(|d| d.insert_temp(id, memory));
        picked
    }

    fn build_popover<'b>(&self, id: Id, label: &'b str) -> Popover<'b> {
        let (anchor, placement) = match self.anchor {
            MenuAnchor::Below(rect) => (PopoverAnchor::Rect(rect), Placement::BelowEnd),
            MenuAnchor::Point(pos) => (PopoverAnchor::Point(pos), Placement::AtPoint),
            MenuAnchor::Side(rect) => (PopoverAnchor::Rect(rect), Placement::SideStart),
        };
        let popover = Popover::new(id.with("popover"), anchor)
            .placement(placement)
            .dismiss_on_resize(true)
            .dismiss_on_scroll(true)
            .hold_open(self.hold_open)
            .role(Role::Menu)
            .label(label)
            .metrics(PopoverMetrics {
                shadow_y: self.metrics.shadow_y,
                shadow_blur: self.metrics.shadow_blur,
                ..PopoverMetrics::default()
            });
        self.link.apply(popover)
    }

    fn max_height_pts(&self, screen: Rect) -> f32 {
        let margin = du(self.metrics.viewport_margin.or(dim::MARGIN_SCREEN));
        let default_du =
            (screen.height() - 2.0 * margin).max(du(16.0)) / operator_ui_tokens::DU_POINTS;
        du(self.metrics.max_height.or(default_du))
    }

    fn drive_open(
        &self,
        ctx: &Context,
        drive: DriveCtx<'_>,
        open: &mut bool,
        memory: &mut MenuMemory,
    ) -> Option<String> {
        if drive.just_placed
            && let Some(first) = first_enabled(self.items)
        {
            memory.focused = Some(first);
            ctx.memory_mut(|m| m.request_focus(drive.id.with(("item", first))));
        }
        let mut picked = if memory.open_sub.is_none() {
            handle_keys(
                ctx,
                drive.id,
                self.items,
                self.link.parent_layer.is_some(),
                open,
                memory,
                drive.item_rects,
            )
        } else {
            None
        };
        let sub_cfg = SubmenuConfig {
            items: self.items,
            metrics: self.metrics,
            submenu_icon: self.submenu_icon,
            link: self.link,
            hold_open: self.hold_open,
            slots: self.shared,
        };
        if let Some(sub_picked) = show_submenu(ctx, drive.id, drive.layer_id, sub_cfg, memory) {
            picked = Some(sub_picked);
        }
        picked
    }
}

struct DriveCtx<'a> {
    id: Id,
    layer_id: Id,
    just_placed: bool,
    item_rects: &'a [Rect],
}

#[cfg(test)]
mod tests;
