//! The header and the action row of a dialog.

use egui::{
    Align, Frame, Id, Layout, Painter, Rect, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, Vec2,
    layers::ShapeIdx, pos2, vec2,
};

use super::{Dialog, DialogMetrics, locked};
use crate::components::action_button::{ActionButton, ButtonVariant};
use crate::components::icon_button::IconButton;
use crate::core::action::Action;
use crate::core::border::{Outline, paint_border};
use crate::core::button::ButtonProps;
use crate::core::elevation::{EDGE_STRENGTH, shadow_mesh};
use crate::core::icon::{Icon, icons};
use crate::core::palette::Palette;
use crate::core::state::{Activity, ControlState, Look};
use crate::core::text::wrapped;
use crate::core::theme::Theme;
use crate::core::typography::{TextStyle, Type};
use crate::core::units::{BORDER, dim, du};

/// What the person asked of the dialog this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    None,
    Close,
}

impl Asked {
    pub fn or(self, other: Asked) -> Asked {
        if self == Asked::None { other } else { self }
    }
}

/// The confirm request: the action, the dialog's activity and its look this frame.
pub struct Footer<'f, 'a> {
    pub action: Option<Action<'a, ()>>,
    pub activity: &'f mut Activity,
    pub look: &'f Look,
}

/// Title, close button unless there is a confirm action, and the divider below.
pub fn header(
    ui: &mut Ui,
    dialog: &Dialog<'_>,
    width: f32,
    has_confirm: bool,
    theme: &Theme,
) -> Asked {
    let m = dialog.metrics;
    let pad = du(m.header_padding.or(dim::GUTTER));
    let start = du(dim::MARGIN_SCREEN);
    let close = du(m.close_size.or(dim::ROW_COMPACT));
    let with_close = !has_confirm && dialog.dismissible;
    let room = width - start - pad - if with_close { close + pad } else { 0.0 };
    let title = wrapped(
        ui,
        theme.rich(
            dialog.title,
            TextStyle::of(Type::ScreenTitle),
            theme.palette.text_primary,
        ),
        room,
    );
    let height = title.size().y.max(close) + 2.0 * pad;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().galley(
        pos2(rect.left() + start, rect.center().y - title.size().y / 2.0).round(),
        title,
        theme.palette.text_primary,
    );
    let mut asked = Asked::None;
    if with_close {
        let place = Rect::from_min_size(
            pos2(rect.right() - pad - close, rect.center().y - close / 2.0),
            vec2(close, close),
        );
        let label = theme.text(None, "dialog.close");
        let icon = theme.icon(None, "dialog.close", Icon::system(&icons::CLOSE));
        if ui
            .scope_builder(UiBuilder::new().max_rect(place), |ui| {
                IconButton::new(icon, &label).show(ui).clicked()
            })
            .inner
        {
            asked = Asked::Close;
        }
    }
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - BORDER / 2.0,
        Stroke::new(BORDER, theme.palette.divider),
    );
    asked
}

/// The action row: the caller's actions, then Cancel and confirm when there is a confirm action.
pub fn actions(
    ui: &mut Ui,
    dialog: &Dialog<'_>,
    width: f32,
    footer: Footer<'_, '_>,
    extra: impl FnOnce(&mut Ui),
    theme: &Theme,
) -> Asked {
    let height = du(dim::ROW_STANDARD) + 2.0 * du(dim::PAD_CARD);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.top() + BORDER / 2.0,
        Stroke::new(BORDER, theme.palette.divider),
    );
    let inner = rect.shrink2(vec2(du(dim::MARGIN_SCREEN), du(dim::PAD_CARD)));
    let is_locked = locked(footer.look);
    let mut asked = Asked::None;
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::right_to_left(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(du(dim::GUTTER), 0.0);
            if let Some(action) = footer.action {
                let variant = if dialog.destructive {
                    ButtonVariant::Danger
                } else {
                    ButtonVariant::Primary
                };
                let confirm_text = theme.text(dialog.confirm_text, "dialog.confirm");
                let state = footer.look.state();
                let mut confirm = ActionButton::new(&confirm_text).variant(variant);
                if state != ControlState::Idle {
                    confirm = confirm.state(state);
                }
                if confirm.show(ui).clicked() && !is_locked {
                    let now = ui.input(|input| input.time);
                    action((), footer.activity.start(ui.ctx(), now));
                }
                let cancel_text = theme.text(dialog.cancel_text, "dialog.cancel");
                if ActionButton::new(&cancel_text)
                    .enabled(!is_locked)
                    .show(ui)
                    .clicked()
                {
                    asked = Asked::Close;
                }
            }
            extra(ui);
        },
    );
    asked
}

/// The body: padded, spaced by the gap, and scrolled once it is taller than `size.y`.
pub fn body(ui: &mut Ui, id: Id, size: Vec2, m: &DialogMetrics, content: impl FnOnce(&mut Ui)) {
    let pad = du(m.padding.or(dim::MARGIN_SCREEN));
    let gap = du(m.gap.or(dim::PAD_CARD));
    ui.scope_builder(UiBuilder::new(), |ui| {
        ScrollArea::vertical()
            .id_salt(id)
            .max_height(size.y)
            .show(ui, |ui| {
                Frame::new().inner_margin(pad).show(ui, |ui| {
                    ui.set_width(size.x - 2.0 * pad);
                    ui.spacing_mut().item_spacing = vec2(gap, gap);
                    content(ui);
                });
            });
    });
}

/// The raised panel under the content, in the slot `background`, and its state border: accent
/// at rest, the request's segment and result while it runs.
pub fn panel(painter: &Painter, background: ShapeIdx, whole: Rect, look: &Look, palette: &Palette) {
    let shadow = shadow_mesh(whole, du(dim::RAISED_SHADOW), palette.shadow, EDGE_STRENGTH);
    let fill = Shape::rect_filled(whole, 0.0, palette.surface);
    painter.set(background, Shape::Vec(vec![Shape::mesh(shadow), fill]));
    let rest = Outline::of(ControlState::Idle, palette);
    let base = if look.moves() {
        rest
    } else {
        Outline {
            color: palette.accent,
            ..rest
        }
    };
    paint_border(painter, whole, base, look, 1.0, palette);
}
