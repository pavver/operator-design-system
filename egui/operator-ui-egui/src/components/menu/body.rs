//! Menu body layout: header, footer, scrollable item list, separators and row interaction.

use egui::{Frame, Id, Margin, Rect, Response, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::components::popover::FloatLimit;
use crate::core::icon::Icon;
use crate::core::theme::Theme;
use crate::core::units::BORDER;

use super::keys::MenuMemory;
use super::model::{MenuItem, MenuMetrics};
use super::rows::{Layout, RowArgs, paint_row};
use super::submenu::SharedSlots;

pub(super) type OnceSlot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

pub(super) struct BodyCtx<'a> {
    pub(super) id: Id,
    pub(super) items: &'a [MenuItem],
    pub(super) metrics: MenuMetrics,
    pub(super) is_root: bool,
    pub(super) limit: FloatLimit,
    pub(super) screen_w: f32,
    pub(super) max_h_pts: f32,
    pub(super) submenu_icon: Icon,
    pub(super) shared: SharedSlots<'a>,
    pub(super) theme: &'a Theme,
}

pub(super) struct RenderOut<'a> {
    pub(super) memory: &'a mut MenuMemory,
    pub(super) item_rects: &'a mut Vec<Rect>,
    pub(super) picked: &'a mut Option<String>,
}

/// Renders the root chrome, scrollable item list and optional slots inside the popover.
pub(super) fn render_body(
    ui: &mut Ui,
    ctx: BodyCtx<'_>,
    chrome: (Option<OnceSlot<'_>>, Option<OnceSlot<'_>>),
    out: &mut RenderOut<'_>,
) {
    let (header, footer) = chrome;
    let max_w = ctx.limit.max_width.unwrap_or(ctx.screen_w);
    let layout = Layout::resolve(ui, ctx.items, ctx.metrics, ctx.theme, max_w);
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    if ctx.is_root
        && let Some(h) = header
    {
        paint_header(ui, layout, ctx.theme, h);
    }
    if let Some(before) = ctx.shared.before_options {
        before(ui);
    }
    let scroll_max = ctx
        .limit
        .max_height
        .map_or(ctx.max_h_pts, |h| h.min(ctx.max_h_pts));
    ScrollArea::vertical()
        .id_salt(ctx.id.with("scroll"))
        .max_height(scroll_max)
        .show(ui, |ui| {
            render_items(ui, &ctx, layout, out);
        });
    if let Some(after) = ctx.shared.after_options {
        after(ui);
    }
    if ctx.is_root
        && let Some(f) = footer
    {
        paint_footer(ui, layout, ctx.theme, f);
    }
}

fn render_items(ui: &mut Ui, ctx: &BodyCtx<'_>, layout: Layout, out: &mut RenderOut<'_>) {
    ui.add_space(layout.pad_y);
    if ctx.items.is_empty()
        && let Some(empty) = ctx.shared.empty
    {
        empty(ui);
    }
    for (idx, item) in ctx.items.iter().enumerate() {
        if item.separator {
            paint_separator(ui, layout, ctx.theme);
        }
        let sub_open = out
            .memory
            .open_sub
            .as_ref()
            .is_some_and(|(open_id, _)| open_id == &item.id);
        let row = paint_row(
            ui,
            RowArgs {
                id: ctx.id.with(("item", idx)),
                item,
                layout,
                metrics: ctx.metrics,
                submenu_icon: ctx.submenu_icon,
                submenu_open: sub_open,
                focused: out.memory.focused == Some(idx),
                option_slot: ctx.shared.option,
            },
            ctx.theme,
        );
        out.item_rects.push(row.rect);
        update_row_interaction(idx, item, &row, out.memory, out.picked);
    }
    ui.add_space(layout.pad_y);
}

fn update_row_interaction(
    idx: usize,
    item: &MenuItem,
    row: &Response,
    memory: &mut MenuMemory,
    picked: &mut Option<String>,
) {
    if row.has_focus() {
        memory.focused = Some(idx);
    }
    if !item.enabled {
        return;
    }
    if row.hovered() {
        memory.open_sub = item.has_submenu().then(|| (item.id.clone(), row.rect));
    }
    if row.clicked() {
        if item.has_submenu() {
            memory.open_sub = Some((item.id.clone(), row.rect));
        } else {
            *picked = Some(item.id.clone());
        }
    }
}

fn paint_separator(ui: &mut Ui, layout: Layout, theme: &Theme) {
    let total_h = layout.pad_y * 2.0 + BORDER;
    let (rect, _) = ui.allocate_exact_size(vec2(layout.width, total_h), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_divider(ui, rect.left(), rect.right(), rect.center().y, theme);
    }
}

fn paint_header(ui: &mut Ui, layout: Layout, theme: &Theme, slot: impl FnOnce(&mut Ui)) {
    let top = ui.cursor().top();
    paint_chrome_slot(ui, layout, layout.header_pad_y, slot);
    let bottom = ui.cursor().top().max(top);
    let left = ui.min_rect().left();
    paint_divider(ui, left, left + layout.width, bottom, theme);
}

fn paint_footer(ui: &mut Ui, layout: Layout, theme: &Theme, slot: impl FnOnce(&mut Ui)) {
    let top = ui.cursor().top();
    let left = ui.min_rect().left();
    paint_divider(ui, left, left + layout.width, top, theme);
    paint_chrome_slot(ui, layout, layout.pad_y, slot);
}

fn paint_chrome_slot(ui: &mut Ui, layout: Layout, pad_y: f32, slot: impl FnOnce(&mut Ui)) {
    let margin = Margin {
        left: layout.pad_start.round() as i8,
        right: layout.pad_end.round() as i8,
        top: pad_y.round() as i8,
        bottom: pad_y.round() as i8,
    };
    Frame::NONE.inner_margin(margin).show(ui, |ui| {
        ui.set_min_width((layout.width - layout.pad_start - layout.pad_end).max(0.0));
        slot(ui);
    });
}

fn paint_divider(ui: &Ui, left: f32, right: f32, y: f32, theme: &Theme) {
    ui.painter().line_segment(
        [pos2(left, y), pos2(right, y)],
        Stroke::new(BORDER, theme.palette.divider),
    );
}
