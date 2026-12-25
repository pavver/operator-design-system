//! `Popover` (`docs/components/popover.md`): floating layer attached to an anchor, the shared
//! base of menus, pickers and hover cards.

mod paint;
pub mod placement;
mod state;
mod types;

use std::hash::Hash;

use egui::{Area, Context, Frame, Id, IdSalt, Order, Rect, Role, Sense, Ui, WidgetInfo, vec2};

use crate::core::motion::Preset;
use crate::core::theme::Theme;
use crate::core::units::du;

use paint::{apply_transform, paint_surface};
pub use placement::{origin_from_anchor, place, side_from_anchor};
use state::{DismissRules, LayerRegistry, Memory, restore_focus, should_dismiss};
pub use types::{
    FloatLimit, LayerAlign, LayerLink, LayerSide, Placed, Placement, PopoverAnchor, PopoverMetrics,
    PopoverResponse, Transition, TransitionSide,
};

/// The change of `docs/changes/popover/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-04-2103-grow-from-anchor";

type SlotFn<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

struct PopoverSlots<'a> {
    header: Option<SlotFn<'a>>,
    actions: Option<SlotFn<'a>>,
    footer: Option<SlotFn<'a>>,
}

/// Floating layer attached to a [`PopoverAnchor`].
pub struct Popover<'a> {
    id_salt: IdSalt,
    anchor: PopoverAnchor,
    placement: Placement,
    dismiss: DismissRules,
    restore_focus: bool,
    passive: bool,
    role: Option<Role>,
    label: Option<&'a str>,
    layer_id: Option<Id>,
    link: LayerLink,
    metrics: PopoverMetrics,
    slots: PopoverSlots<'a>,
}

impl<'a> Popover<'a> {
    pub fn new(id_salt: impl Hash + std::fmt::Debug, anchor: PopoverAnchor) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            anchor,
            placement: Placement::BelowStart,
            dismiss: DismissRules {
                outside: true,
                escape: true,
                resize: false,
                scroll: false,
                hold_open: false,
            },
            restore_focus: true,
            passive: false,
            role: None,
            label: None,
            layer_id: None,
            link: LayerLink::default(),
            metrics: PopoverMetrics::default(),
            slots: PopoverSlots {
                header: None,
                actions: None,
                footer: None,
            },
        }
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn dismiss_on_outside(mut self, dismiss: bool) -> Self {
        self.dismiss.outside = dismiss;
        self
    }

    pub fn dismiss_on_escape(mut self, dismiss: bool) -> Self {
        self.dismiss.escape = dismiss;
        self
    }

    pub fn dismiss_on_resize(mut self, dismiss: bool) -> Self {
        self.dismiss.resize = dismiss;
        self
    }

    pub fn dismiss_on_scroll(mut self, dismiss: bool) -> Self {
        self.dismiss.scroll = dismiss;
        self
    }

    pub fn hold_open(mut self, hold: bool) -> Self {
        self.dismiss.hold_open = hold;
        self
    }

    pub fn restore_focus(mut self, restore: bool) -> Self {
        self.restore_focus = restore;
        self
    }

    pub fn passive(mut self, passive: bool) -> Self {
        self.passive = passive;
        self
    }

    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn layer_id(mut self, id: Id) -> Self {
        self.layer_id = Some(id);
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

    pub fn metrics(mut self, metrics: PopoverMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    pub fn header(mut self, slot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.slots.header = Some(Box::new(slot));
        self
    }

    pub fn actions(mut self, slot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.slots.actions = Some(Box::new(slot));
        self
    }

    pub fn footer(mut self, slot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.slots.footer = Some(Box::new(slot));
        self
    }

    /// Shows the layer while `open` is true or its exit plays. Clears `open` when dismissed.
    pub fn show<R>(
        mut self,
        ctx: &Context,
        open: &mut bool,
        content: impl FnOnce(&mut Ui, FloatLimit) -> R,
    ) -> Option<PopoverResponse<R>> {
        let id = self
            .layer_id
            .unwrap_or_else(|| Id::unique(("operator-popover", self.id_salt)));
        let screen = ctx.content_rect();
        let theme = Theme::get(ctx);
        let (mut memory, progress) = self.advance_state(ctx, id, screen, open, &theme)?;
        let closing = memory.closing.is_some();
        let first_measure = memory.last_size.is_none();
        let placed = self.compute_placement(memory.last_size, screen);
        let preset = self.active_preset(closing, &theme);
        let frame = preset.frame(progress);
        let opacity = if first_measure { 0.0 } else { frame.opacity };
        let order = if self.passive {
            Order::Tooltip
        } else {
            Order::Foreground
        };
        let slots = std::mem::replace(
            &mut self.slots,
            PopoverSlots {
                header: None,
                actions: None,
                footer: None,
            },
        );
        let label = theme.text(self.label, "popover.label");
        let (role, metrics) = (self.role, self.metrics);

        let area = Area::new(id)
            .order(order)
            .fixed_pos(placed.rect.left_top())
            .interactable(!self.passive && !closing)
            .constrain(false)
            .show(ctx, |ui| {
                ui.set_opacity(opacity);
                apply_area_limits(ui, placed);
                let bg_slot = ui.painter().add(egui::Shape::Noop);
                let inner = render_body(ui, role, &label, slots, content, placed.limit);
                let rect = ui.min_rect();
                paint_surface(ui.painter(), bg_slot, rect, metrics, &theme);
                (inner, rect)
            });

        let (inner, rect) = area.inner;
        apply_transform(
            ctx,
            area.response.layer_id,
            preset,
            frame,
            self.anchor,
            rect,
        );
        let just_placed = self.finish_frame(
            ctx,
            &mut memory,
            FrameFinish {
                id,
                rect,
                screen,
                first_measure,
                progress,
            },
        );
        Some(PopoverResponse {
            inner,
            rect,
            layer_id: id,
            just_placed,
            closing,
        })
    }

    fn advance_state(
        &self,
        ctx: &Context,
        id: Id,
        screen: Rect,
        open: &mut bool,
        theme: &Theme,
    ) -> Option<(Memory, f32)> {
        let now = ctx.input(|i| i.time);
        let prev = ctx.data(|d| d.get_temp::<Memory>(id)).unwrap_or_default();
        let was_open = prev.is_open();
        if *open
            && was_open
            && should_dismiss(ctx, id, self.anchor, prev.last_screen, screen, self.dismiss)
        {
            *open = false;
        }
        let prev_focus = if *open && !was_open {
            ctx.memory(|m| m.focused())
        } else {
            prev.previous_focus
        };
        let memory = prev.follow(*open, now, prev_focus);
        if was_open && !*open && self.restore_focus {
            restore_focus(ctx, memory.previous_focus);
        }
        let exit = self.link.exit.unwrap_or(self.link.enter);
        let Some(progress) = memory.progress(now, self.link.enter, exit, theme.motion) else {
            ctx.data_mut(|d| d.remove::<Memory>(id));
            return None;
        };
        Some((memory, progress))
    }

    fn active_preset(&self, closing: bool, theme: &Theme) -> Preset {
        let tr = if closing {
            self.link.exit.unwrap_or(self.link.enter)
        } else {
            self.link.enter
        };
        tr.preset.under(theme.motion)
    }

    fn compute_placement(&self, last_size: Option<egui::Vec2>, screen: Rect) -> Placed {
        let size = last_size.unwrap_or(vec2(0.0, 0.0));
        let gap = du(self.metrics.gap.or(0.0));
        let offset = vec2(
            du(self.metrics.offset_x.or(0.0)),
            du(self.metrics.offset_y.or(0.0)),
        );
        place(self.anchor, self.placement, size, screen, gap, offset)
    }

    fn finish_frame(&self, ctx: &Context, memory: &mut Memory, f: FrameFinish) -> bool {
        let closing = memory.closing.is_some();
        if !closing && !self.passive {
            LayerRegistry::record(ctx, f.id, self.link.parent_layer, f.rect);
        }
        let just_placed = !f.first_measure && !memory.placed_once;
        if !f.first_measure {
            memory.placed_once = true;
        }
        memory.last_size = Some(f.rect.size());
        memory.last_rect = Some(f.rect);
        memory.last_screen = Some(f.screen);
        ctx.data_mut(|d| d.insert_temp(f.id, memory.clone()));
        if f.first_measure || f.progress < 1.0 || closing {
            ctx.request_repaint();
        }
        just_placed
    }
}

struct FrameFinish {
    id: Id,
    rect: Rect,
    screen: Rect,
    first_measure: bool,
    progress: f32,
}

fn apply_area_limits(ui: &mut Ui, placed: Placed) {
    if let Some(w) = placed.forced_width {
        ui.set_min_width(w);
        ui.set_max_width(w);
    } else if let Some(w) = placed.limit.max_width {
        ui.set_max_width(w);
    }
    if let Some(h) = placed.limit.max_height {
        ui.set_max_height(h);
    }
}

fn render_body<R>(
    ui: &mut Ui,
    role: Option<Role>,
    label: &str,
    slots: PopoverSlots<'_>,
    content: impl FnOnce(&mut Ui, FloatLimit) -> R,
    limit: FloatLimit,
) -> R {
    Frame::NONE
        .show(ui, |ui| {
            if let Some(role) = role {
                // The role node covers the layer without taking layout space.
                let r = ui.interact(ui.max_rect(), ui.scope_id().with("role"), Sense::hover());
                r.widget_info(|| WidgetInfo::labeled(role, true, label));
            }
            if let Some(h) = slots.header {
                h(ui);
            }
            let out = content(ui, limit);
            if let Some(a) = slots.actions {
                a(ui);
            }
            if let Some(f) = slots.footer {
                f(ui);
            }
            out
        })
        .inner
}

#[cfg(test)]
mod tests;
