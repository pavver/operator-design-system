//! Recursive submenu hosting and slot propagation for [`Menu`](super::Menu).

use egui::{Context, Id, Ui};

use crate::components::popover::LayerLink;
use crate::core::icon::Icon;

use super::Menu;
use super::keys::MenuMemory;
use super::model::{MenuAnchor, MenuItem, MenuMetrics};
use super::rows::OptionSlot;

pub(super) type UiSlot<'a> = &'a dyn Fn(&mut Ui);

/// Slots that propagate from a root [`Menu`](super::Menu) into every nested submenu.
#[derive(Clone, Copy, Default)]
pub(super) struct SharedSlots<'a> {
    pub(super) before_options: Option<UiSlot<'a>>,
    pub(super) after_options: Option<UiSlot<'a>>,
    pub(super) empty: Option<UiSlot<'a>>,
    pub(super) option: Option<OptionSlot<'a>>,
}

/// Configuration forwarded when spawning a nested submenu.
pub(super) struct SubmenuConfig<'a> {
    pub(super) items: &'a [MenuItem],
    pub(super) metrics: MenuMetrics,
    pub(super) submenu_icon: Option<Icon>,
    pub(super) link: LayerLink,
    pub(super) hold_open: bool,
    pub(super) slots: SharedSlots<'a>,
}

/// Renders the currently open submenu, if any, and returns a command picked inside it.
pub(super) fn show_submenu(
    ctx: &Context,
    id: Id,
    parent_layer: Id,
    config: SubmenuConfig<'_>,
    memory: &mut MenuMemory,
) -> Option<String> {
    let (sub_id, rect) = memory.open_sub.clone()?;
    let item = config.items.iter().find(|i| i.id == sub_id)?;
    let mut sub_open = true;
    let mut sub = Menu::new(id.with(("sub", &item.id)), &item.children)
        .anchor(MenuAnchor::Side(rect))
        .label(&item.label)
        .metrics(config.metrics)
        .hold_open(config.hold_open);
    sub.link = LayerLink {
        parent_layer: Some(parent_layer),
        ..config.link
    };
    sub.submenu_icon = config.submenu_icon;
    sub.shared = config.slots;
    let picked = sub.show(ctx, &mut sub_open);
    if !sub_open {
        memory.open_sub = None;
        if let Some(idx) = config.items.iter().position(|i| i.id == sub_id) {
            memory.focused = Some(idx);
            ctx.memory_mut(|m| m.request_focus(id.with(("item", idx))));
        }
    }
    picked
}
