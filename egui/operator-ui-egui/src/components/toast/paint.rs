//! Painting one toast: the compact row, or the tall layout for text of four lines and more.

use egui::{Align, Rect, Role, Sense, Ui, UiBuilder, WidgetInfo, pos2, vec2};

use super::{Toast, Tone};
use crate::components::icon_button::IconButton;
use crate::core::elevation::{paint_raised_outline, paint_raised_shadow};
use crate::core::icon::{Icon, icons, paint_icon};
use crate::core::text::{galley, wrapped};
use crate::core::theme::Theme;
use crate::core::typography::{MEDIUM, TextStyle, Type};
use crate::core::units::{BORDER_THICK, dim, du};

/// What the person pressed on a toast this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pressed {
    pub dismissed: bool,
    pub acted: bool,
}

/// From this many wrapped lines the toast takes the tall layout ...
const TALL_FROM: usize = 4;
/// ... and only at this many or fewer it goes back.
const COMPACT_AT: usize = 2;

/// Whether the toast is tall after its text wrapped into `lines` at the compact width.
pub fn tall_after(was_tall: bool, lines: usize) -> bool {
    if was_tall {
        lines > COMPACT_AT
    } else {
        lines >= TALL_FROM
    }
}

fn tone_color(tone: Tone, theme: &Theme) -> egui::Color32 {
    let p = &theme.palette;
    match tone {
        Tone::Info => p.info,
        Tone::Success => p.success,
        Tone::Warning => p.warning,
        Tone::Error => p.error,
    }
}

pub fn toast(ui: &mut Ui, toast: &mut Toast, width: f32, theme: &Theme) -> Pressed {
    let palette = theme.palette;
    let tone = toast.spec.tone;
    let color = tone_color(tone, theme);
    let pad_y = du(dim::PAD_TIGHT);
    let start = du(dim::PAD_CARD);
    let end = du(dim::PAD_TIGHT);
    let icon_size = du(dim::ICON_XLARGE);
    let button = du(dim::ROW_COMPACT);
    let caption = TextStyle::of(Type::Caption).weight(MEDIUM);
    let action = toast.spec.action.as_ref().map(|label| {
        galley(
            ui,
            theme.rich(label.to_uppercase(), caption, palette.accent),
        )
    });
    let action_width = action
        .as_ref()
        .map_or(0.0, |label| label.size().x + 2.0 * du(dim::GUTTER));
    let compact_text = width
        - start
        - icon_size
        - du(dim::GUTTER)
        - action_width
        - button
        - end
        - du(dim::PAD_SMALL);
    let body = TextStyle::of(Type::Body);
    let message = wrapped(
        ui,
        theme.rich(&toast.spec.text, body, palette.text_primary),
        compact_text,
    );
    toast.tall = tall_after(toast.tall, message.rows.len());
    let message = if toast.tall {
        wrapped(
            ui,
            theme.rich(&toast.spec.text, body, palette.text_primary),
            width - start - end - du(dim::PAD_SMALL),
        )
    } else {
        message
    };
    let header = icon_size.max(button);
    let height = if toast.tall {
        pad_y + header + du(dim::GUTTER) + message.size().y + du(dim::PAD_CARD)
    } else {
        (message.size().y + 2.0 * pad_y).max(du(dim::ROW_CONTROL))
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let role = if tone == Tone::Error {
        Role::Alert
    } else {
        Role::Status
    };
    response.widget_info(|| WidgetInfo::labeled(role, true, &toast.spec.text));
    let painter = ui.painter().clone();
    paint_raised_shadow(&painter, rect, dim::RAISED_SHADOW, &palette);
    painter.rect_filled(rect, 0.0, palette.surface);
    painter.rect_filled(
        Rect::from_min_size(rect.min, vec2(BORDER_THICK, height)),
        0.0,
        color,
    );
    paint_raised_outline(&painter, rect, &palette);
    let row = Rect::from_min_size(
        pos2(rect.left(), rect.top() + pad_y),
        vec2(
            width,
            if toast.tall {
                header
            } else {
                height - 2.0 * pad_y
            },
        ),
    );
    let icon_center = pos2(rect.left() + start + icon_size / 2.0, row.center().y);
    paint_icon(
        ui,
        theme.icon(None, tone.key(), tone.icon()),
        icon_center,
        icon_size,
        color,
    );
    let text_left = rect.left() + start + icon_size + du(dim::GUTTER);
    if toast.tall {
        let name = galley(
            ui,
            theme.rich(theme.text(None, tone.key()).to_uppercase(), caption, color),
        );
        crate::core::text::paint_aligned(
            &painter,
            Rect::from_x_y_ranges(text_left..=rect.right(), row.y_range()),
            name,
            Align::Min,
            color,
        );
        let top = row.bottom() + du(dim::GUTTER);
        painter.galley(
            pos2(rect.left() + start, top).round(),
            message,
            palette.text_primary,
        );
    } else {
        let top = row.center().y - message.size().y / 2.0;
        painter.galley(pos2(text_left, top).round(), message, palette.text_primary);
    }
    buttons(ui, row, action, button, end, theme)
}

/// The action and the close button at the end of the row.
fn buttons(
    ui: &mut Ui,
    row: Rect,
    action: Option<std::sync::Arc<egui::Galley>>,
    button: f32,
    end: f32,
    theme: &Theme,
) -> Pressed {
    let close = Rect::from_min_size(
        pos2(row.right() - end - button, row.center().y - button / 2.0),
        vec2(button, button),
    );
    let label = theme.text(None, "toast.dismiss");
    let dismissed = ui
        .scope_builder(UiBuilder::new().max_rect(close), |ui| {
            IconButton::new(
                theme.icon(None, "toast.dismiss", Icon::system(&icons::CLOSE)),
                &label,
            )
            .show(ui)
            .clicked()
        })
        .inner;
    let acted = action.is_some_and(|galley| {
        let width = galley.size().x + 2.0 * du(dim::GUTTER);
        let place =
            Rect::from_min_size(pos2(close.left() - width, close.top()), vec2(width, button));
        let text = galley.text().to_owned();
        let response = ui.interact(
            place,
            ui.scope_id().with(("toast-action", text.as_str())),
            Sense::click(),
        );
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &text));
        if response.hovered() {
            ui.painter().rect_filled(place, 0.0, theme.palette.hover);
        }
        crate::core::text::paint_aligned(
            ui.painter(),
            place,
            galley,
            Align::Center,
            theme.palette.accent,
        );
        response.clicked()
    });
    Pressed { dismissed, acted }
}
