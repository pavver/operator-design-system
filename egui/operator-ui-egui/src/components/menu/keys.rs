//! Keyboard navigation and per-menu state for [`Menu`](super::Menu).

use egui::{Context, Id, Key, Modifiers, Rect};

use crate::core::keys::{Arrows, arrow_steps};

use super::model::{MenuItem, next_enabled};

/// State remembered between frames for one [`Menu`](super::Menu).
#[derive(Clone, Debug, Default)]
pub(super) struct MenuMemory {
    pub(super) focused: Option<usize>,
    pub(super) open_sub: Option<(String, Rect)>,
}

/// Processes arrow, Enter, Space and Tab keys for the deepest open menu.
pub(super) fn handle_keys(
    ctx: &Context,
    id: Id,
    items: &[MenuItem],
    is_submenu: bool,
    open: &mut bool,
    memory: &mut MenuMemory,
    item_rects: &[Rect],
) -> Option<String> {
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
        *open = false;
        return None;
    }
    if step_vertical(ctx, id, items, memory) {
        return None;
    }
    let h_step = arrow_steps(ctx, Arrows::Horizontal);
    if h_step < 0 && is_submenu {
        *open = false;
        return None;
    }
    let activate = ctx.input_mut(|i| {
        i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Space)
    });
    activate_focused(items, memory, item_rects, h_step > 0, activate)
}

fn step_vertical(ctx: &Context, id: Id, items: &[MenuItem], memory: &mut MenuMemory) -> bool {
    let v_step = -arrow_steps(ctx, Arrows::Vertical);
    if v_step == 0 {
        return false;
    }
    if let Some(next) = next_enabled(items, memory.focused, v_step) {
        memory.focused = Some(next);
        ctx.memory_mut(|m| m.request_focus(id.with(("item", next))));
    }
    true
}

fn activate_focused(
    items: &[MenuItem],
    memory: &mut MenuMemory,
    item_rects: &[Rect],
    open_sub_key: bool,
    activate: bool,
) -> Option<String> {
    let idx = memory.focused?;
    let item = items.get(idx).filter(|item| item.enabled)?;
    if (open_sub_key || activate) && item.has_submenu() {
        if let Some(&rect) = item_rects.get(idx) {
            memory.open_sub = Some((item.id.clone(), rect));
        }
        return None;
    }
    activate.then(|| item.id.clone())
}
