//! `TextField` (`docs/components/text-field.md`): a single-line text input on the [`Field`]
//! shell, with an async SAVE button and an optional password reveal toggle.

mod controls;
mod input;
mod save;

use std::cell::Cell;

use egui::{Context, FontId, Id, Response, Ui};

use crate::components::field::{
    Field, FieldCommon, FieldProps, InputProps, InputText, Slot, leave,
};
use crate::core::action::{Action, Completer};
use crate::core::icon::{Icon, icons};
use crate::core::state::{ControlState, Look};
use crate::core::theme::Theme;
use crate::core::units::{Metric, dim, du};
use controls::{Controls, RevealProps, SaveProps};
use input::Input;
use save::SaveCycle;

/// The change of `docs/changes/text-field/` this implementation is brought up to.
pub const SYNCED_TO: &str = "2026-12-05-1700-save-icon";

/// The metric props of TextField besides the field ones, in DU; unset keeps the design value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextFieldMetrics {
    pub icon_size: Metric,
    pub save_min_width: Metric,
    pub save_max_width: Metric,
}

/// The texts and icons of the built-in buttons; unset resolves through the theme.
#[derive(Clone, Debug, Default)]
struct Builtins {
    save_text: Option<String>,
    save_icon: Option<Icon>,
    show_password_label: Option<String>,
    hide_password_label: Option<String>,
    reveal_icon: Option<Icon>,
    conceal_icon: Option<Icon>,
}

pub struct TextField<'a> {
    value: &'a mut String,
    common: FieldCommon<'a>,
    input: InputText,
    initial_value: Option<&'a str>,
    on_save: Option<Action<'a, String>>,
    password: bool,
    show_reveal: bool,
    builtins: Builtins,
    metrics: TextFieldMetrics,
}

impl<'a> FieldProps<'a> for TextField<'a> {
    fn common(&mut self) -> &mut FieldCommon<'a> {
        &mut self.common
    }
}

impl<'a> InputProps<'a> for TextField<'a> {
    fn input(&mut self) -> &mut InputText {
        &mut self.input
    }
}

/// What a text field keeps between frames.
#[derive(Clone, Debug, Default)]
struct Memory {
    cycle: SaveCycle,
    revealed: bool,
    /// The baseline when the application gives none: the value at creation, then the saved one.
    baseline: Option<String>,
}

impl<'a> TextField<'a> {
    pub fn new(value: &'a mut String) -> Self {
        Self {
            value,
            common: FieldCommon::default(),
            input: InputText::default(),
            initial_value: None,
            on_save: None,
            password: false,
            show_reveal: true,
            builtins: Builtins::default(),
            metrics: TextFieldMetrics::default(),
        }
    }

    /// The baseline the value is compared with; without it the field keeps the value it was
    /// created with and moves to each saved value.
    pub fn initial_value(mut self, baseline: &'a str) -> Self {
        self.initial_value = Some(baseline);
        self
    }

    /// The async save handler; it enables the save button. It receives a
    /// [`Completer`] to finish from any thread.
    pub fn on_save(mut self, action: impl FnOnce(String, Completer) + 'a) -> Self {
        self.on_save = Some(Box::new(action));
        self
    }

    /// Masks the input.
    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    /// Shows the reveal toggle on a password field (the default).
    pub fn show_reveal(mut self, show: bool) -> Self {
        self.show_reveal = show;
        self
    }

    pub fn save_text(mut self, text: impl Into<String>) -> Self {
        self.builtins.save_text = Some(text.into());
        self
    }

    pub fn save_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.builtins.save_icon = Some(icon.into());
        self
    }

    pub fn show_password_label(mut self, text: impl Into<String>) -> Self {
        self.builtins.show_password_label = Some(text.into());
        self
    }

    pub fn hide_password_label(mut self, text: impl Into<String>) -> Self {
        self.builtins.hide_password_label = Some(text.into());
        self
    }

    pub fn reveal_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.builtins.reveal_icon = Some(icon.into());
        self
    }

    pub fn conceal_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.builtins.conceal_icon = Some(icon.into());
        self
    }

    pub fn text_metrics(mut self, metrics: TextFieldMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// Shows the field and returns the response of its input.
    pub fn show(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::get(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.next_auto_id().with("text-field");
        let input_id = id.with("input");
        let now = ctx.input(|input| input.time);
        let mut memory: Memory = ctx.data(|data| data.get_temp(id)).unwrap_or_default();
        let saved = memory.cycle.poll(now);
        let baseline = self.baseline(&mut memory, saved);
        let look = memory.cycle.look(now);
        let has_save = self.on_save.is_some();
        let save_visible = memory.cycle.update(self.value, &baseline, has_save, &look);
        let external = self.common.external();
        let field_state = external.or(Some(look.state()).filter(|s| *s != ControlState::Idle));
        let blocked = external.is_some_and(ControlState::blocks_input);
        let had_focus = ctx.memory(|mem| mem.has_focus(input_id));
        let held = Cell::new(false);
        let save_clicked = Cell::new(false);
        let revealed = Cell::new(memory.revealed);
        let has_reveal = self.password && self.show_reveal;
        let save = save_visible.then(|| memory.cycle.generation());
        let controls = self.controls(&theme, &look, blocked, save, has_reveal);
        let input = self.input_props(&theme, input_id, revealed.get());
        let slot = (has_reveal || save_visible).then(|| {
            let (revealed, held, save_clicked) = (&revealed, &held, &save_clicked);
            Slot::ui(move |ui| controls.show(ui, revealed, held, save_clicked))
        });
        let field = Field::input(std::mem::take(&mut self.common), field_state, slot);
        let keep_focus = || had_focus && held.get();
        let shown = field.show(ui, |ui| input.show(ui, &theme, self.value, keep_focus));
        let submitted = save_visible && (save_clicked.get() || leave(ui, &shown.control).entered);
        if submitted && !blocked {
            self.start(&ctx, &mut memory, now);
        }
        memory.revealed = revealed.get();
        if memory.cycle.look(now).moves() {
            ctx.request_repaint();
        }
        ctx.data_mut(|data| data.insert_temp(id, memory));
        shown.control
    }

    /// The baseline of this frame; a field that owns its baseline moves it to a saved value.
    fn baseline(&self, memory: &mut Memory, saved: Option<String>) -> String {
        if let Some(baseline) = self.initial_value {
            return baseline.to_owned();
        }
        if let Some(saved) = saved {
            memory.baseline = Some(saved);
        }
        memory
            .baseline
            .get_or_insert_with(|| self.value.clone())
            .clone()
    }

    /// The input of this frame, with its texts resolved.
    fn input_props(&self, theme: &Theme, id: Id, revealed: bool) -> Input {
        let label = self.common.label.as_deref();
        Input {
            id,
            name: self.input.name(theme, "text-field", label),
            placeholder: self.input.placeholder(theme, "text-field"),
            font: FontId::monospace(theme.tu(self.common.metrics.text_style().size)),
            masked: self.password && !revealed,
        }
    }

    /// Starts a save unless one is running.
    fn start(&mut self, ctx: &Context, memory: &mut Memory, now: f64) {
        if memory.cycle.is_pending() {
            return;
        }
        let done = memory.cycle.start(ctx, now, self.value.clone());
        if let Some(action) = self.on_save.take() {
            action(self.value.clone(), done);
        }
    }

    /// The built-in buttons of this frame.
    fn controls(
        &self,
        theme: &Theme,
        look: &Look,
        blocked: bool,
        save: Option<u32>,
        has_reveal: bool,
    ) -> Controls {
        let b = &self.builtins;
        let m = self.metrics;
        let fm = self.common.metrics;
        let reveal = has_reveal.then(|| RevealProps {
            side: fm.slot_side(),
            icon_size: du(m.icon_size.or(dim::ICON_SMALL)),
            show_label: theme.text(b.show_password_label.as_deref(), "text-field.show-password"),
            hide_label: theme.text(b.hide_password_label.as_deref(), "text-field.hide-password"),
            reveal_icon: theme.icon(
                b.reveal_icon,
                "text-field.reveal",
                Icon::system(&icons::VISIBILITY),
            ),
            conceal_icon: theme.icon(
                b.conceal_icon,
                "text-field.conceal",
                Icon::system(&icons::VISIBILITY_OFF),
            ),
        });
        let save = save.map(|generation| SaveProps {
            generation,
            text: theme.text(b.save_text.as_deref(), "text-field.save"),
            icon: theme.icon(b.save_icon, "text-field.save", Icon::system(&icons::SAVE)),
            state: look.state(),
            height: fm.height.or(dim::ROW_STANDARD),
            width: (du(m.save_min_width.or(12.0)), du(m.save_max_width.or(30.0))),
        });
        Controls {
            reveal,
            save,
            enabled: !blocked && self.common.enabled,
        }
    }
}

#[cfg(test)]
mod tests;
