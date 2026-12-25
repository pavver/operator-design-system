//! Painting of menu rows, separators, header and footer.

use egui::{
    Align, Color32, CursorIcon, EventFilter, Id, Rect, Response, Role, Sense, Stroke, StrokeKind,
    Ui, WidgetInfo, pos2, vec2,
};

use crate::core::icon::{Icon, paint_icon};
use crate::core::press::{hover_amount, paint_ripple};
use crate::core::surface::Surface;
use crate::core::text::{galley, paint_aligned, truncated};
use crate::core::theme::Theme;
use crate::core::typography::{TextStyle, Type};
use crate::core::units::{BORDER_THICK, Metric, dim, du};

use super::model::{MenuItem, MenuMetrics};

/// Scoped slot replacing the default row content of one [`MenuItem`].
pub(super) type OptionSlot<'a> = &'a dyn Fn(&mut Ui, &MenuItem);

/// Resolved pixel dimensions for a menu's rows and chrome.
#[derive(Clone, Copy, Debug)]
pub(super) struct Layout {
    pub(super) width: f32,
    pub(super) item_height: f32,
    pub(super) pad_start: f32,
    pub(super) pad_end: f32,
    pub(super) gap: f32,
    pub(super) icon_size: f32,
    pub(super) pad_y: f32,
    pub(super) header_pad_y: f32,
}

impl Layout {
    pub(super) fn resolve(
        ui: &Ui,
        items: &[MenuItem],
        metrics: MenuMetrics,
        theme: &Theme,
        max_viewport_w: f32,
    ) -> Self {
        let min_w = du(metrics.min_width.or(45.0));
        let max_w = du(metrics.max_width.or(80.0)).min(max_viewport_w);
        let pad_start = du(metrics.padding_start.or(dim::GUTTER));
        let pad_end = du(metrics.padding_end.or(dim::PAD_CARD));
        let gap = du(metrics.gap.or(dim::GUTTER));
        let icon_size = du(metrics.icon_size.or(dim::ICON_SMALL));
        let label_style = TextStyle::of(Type::Body).metrics(metrics.font_size, metrics.line_height);
        let shortcut_style =
            TextStyle::of(Type::Caption).metrics(metrics.shortcut_font_size, Metric::UNSET);
        let content_w = items
            .iter()
            .map(|item| {
                let lw = galley(ui, theme.rich(&item.label, label_style, Color32::WHITE))
                    .size()
                    .x;
                let sw = item.shortcut.as_deref().map_or(0.0, |s| {
                    gap + galley(ui, theme.rich(s, shortcut_style, Color32::WHITE))
                        .size()
                        .x
                });
                let cw = if item.has_submenu() {
                    gap + icon_size
                } else {
                    0.0
                };
                pad_start + icon_size + gap + lw + sw + cw + pad_end
            })
            .fold(0.0_f32, f32::max);
        let width = content_w.clamp(min_w.min(max_w), max_w);
        Self {
            width,
            item_height: du(metrics.item_height.or(dim::ROW_COMPACT)),
            pad_start,
            pad_end,
            gap,
            icon_size,
            pad_y: du(metrics.padding_y.or(dim::PAD_TIGHT)),
            header_pad_y: du(metrics.header_padding_y.or(dim::GUTTER)),
        }
    }
}

/// Inputs for painting one menu item row.
pub(super) struct RowArgs<'a> {
    pub(super) id: Id,
    pub(super) item: &'a MenuItem,
    pub(super) layout: Layout,
    pub(super) metrics: MenuMetrics,
    pub(super) submenu_icon: Icon,
    pub(super) submenu_open: bool,
    pub(super) focused: bool,
    pub(super) option_slot: Option<OptionSlot<'a>>,
}

/// Allocates, paints and returns the [`Response`] of one menu item.
pub(super) fn paint_row(ui: &mut Ui, args: RowArgs<'_>, theme: &Theme) -> Response {
    let sense = if args.item.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, _) = ui.allocate_exact_size(
        vec2(args.layout.width, args.layout.item_height),
        Sense::hover(),
    );
    let mut response = ui.interact(rect, args.id, sense);
    lock_focus_keys(ui, args.id, &response);
    response
        .widget_info(|| WidgetInfo::labeled(Role::MenuItem, args.item.enabled, &args.item.label));
    if args.item.enabled && response.hovered() {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        paint_row_visuals(ui, rect, &response, &args, theme);
    }
    response
}

fn lock_focus_keys(ui: &Ui, id: Id, response: &Response) {
    if !response.has_focus() {
        return;
    }
    ui.ctx().memory_mut(|mem| {
        mem.set_focus_lock_filter(
            id,
            EventFilter {
                vertical_arrows: true,
                horizontal_arrows: true,
                tab: true,
                escape: true,
            },
        );
    });
}

fn paint_row_visuals(
    ui: &mut Ui,
    rect: Rect,
    response: &Response,
    args: &RowArgs<'_>,
    theme: &Theme,
) {
    let palette = &theme.palette;
    let bg = row_background(
        ui,
        response,
        args.item.enabled,
        args.submenu_open,
        args.focused,
        palette,
    );
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, 0.0, bg);
    }
    let painter = ui.painter().clone();
    paint_ripple(
        Surface {
            ui,
            painter: &painter,
            rect,
            response,
            palette,
        },
        args.item.enabled,
    );
    if let Some(slot) = args.option_slot {
        let inner = Rect::from_min_max(
            pos2(rect.left() + args.layout.pad_start, rect.top()),
            pos2(rect.right() - args.layout.pad_end, rect.bottom()),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.horizontal_centered(|ui| slot(ui, args.item));
        });
    } else {
        paint_default_content(
            ui,
            rect,
            args.item,
            args.layout,
            args.metrics,
            args.submenu_icon,
            theme,
        );
    }
    if args.focused && args.item.enabled {
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(BORDER_THICK, palette.accent),
            StrokeKind::Inside,
        );
    }
}

fn row_background(
    ui: &Ui,
    response: &Response,
    enabled: bool,
    submenu_open: bool,
    focused: bool,
    palette: &crate::core::palette::Palette,
) -> Color32 {
    if !enabled {
        return Color32::TRANSPARENT;
    }
    if submenu_open {
        return palette.pressed;
    }
    if focused {
        return palette.hover;
    }
    let hover = hover_amount(ui, response);
    if hover > 0.0 {
        crate::core::palette::tint(palette.hover, hover)
    } else {
        Color32::TRANSPARENT
    }
}

fn paint_default_content(
    ui: &Ui,
    rect: Rect,
    item: &MenuItem,
    layout: Layout,
    metrics: MenuMetrics,
    submenu_icon: Icon,
    theme: &Theme,
) {
    let palette = &theme.palette;
    let (text_color, icon_color) = if !item.enabled {
        (palette.text_disabled, palette.text_disabled)
    } else if item.danger {
        (palette.error, palette.error)
    } else {
        (palette.text_primary, palette.icon)
    };

    let icon_left = rect.left() + layout.pad_start;
    if let Some(icon) = item.icon {
        let center = pos2(icon_left + layout.icon_size / 2.0, rect.center().y);
        paint_icon(ui, icon, center, layout.icon_size, icon_color);
    }

    let mut right = rect.right() - layout.pad_end;
    if item.has_submenu() {
        let center = pos2(right - layout.icon_size / 2.0, rect.center().y);
        paint_icon(
            ui,
            submenu_icon,
            center,
            layout.icon_size,
            palette.text_secondary,
        );
        right -= layout.icon_size + layout.gap;
    }
    if let Some(shortcut) = &item.shortcut {
        let style = TextStyle::of(Type::Caption).metrics(metrics.shortcut_font_size, Metric::UNSET);
        let g = galley(ui, theme.rich(shortcut, style, palette.text_secondary));
        let sw = g.size().x;
        let box_rect = Rect::from_min_max(pos2(right - sw, rect.top()), pos2(right, rect.bottom()));
        paint_aligned(
            ui.painter(),
            box_rect,
            g,
            Align::Max,
            palette.text_secondary,
        );
        right -= sw + layout.gap;
    }

    let label_left = icon_left + layout.icon_size + layout.gap;
    let label_w = (right - label_left).max(0.0);
    let style = TextStyle::of(Type::Body).metrics(metrics.font_size, metrics.line_height);
    let g = truncated(ui, theme.rich(&item.label, style, text_color), label_w);
    let label_rect = Rect::from_min_max(pos2(label_left, rect.top()), pos2(right, rect.bottom()));
    paint_aligned(ui.painter(), label_rect, g, Align::Min, text_color);
}
