//! Gallery of the Operator UI egui components in every state, dark and light.

mod backend;
mod pages;

use eframe::egui::{self, CentralPanel, Panel, ScrollArea};
use operator_ui_egui::components::segmented_control::{SegmentItem, SegmentedControl};
use operator_ui_egui::components::theme_toggle::ThemeToggle;
use operator_ui_egui::components::toast::Toasts;
use operator_ui_egui::{Locale, Theme, apply, install_fonts};

use backend::{Backend, Forced};
use pages::Page;

/// The gallery's state: the page, the theme, the backend and each page's values.
struct Gallery {
    page: Page,
    dark: bool,
    uk: bool,
    applied: Option<(bool, bool)>,
    /// The height of the top bar in the frame before.
    bar_height: f32,
    backend: Backend,
    toasts: Toasts,
    values: pages::Values,
}

impl Gallery {
    fn new() -> Self {
        Self {
            page: Page::Buttons,
            dark: true,
            uk: false,
            applied: None,
            bar_height: 0.0,
            backend: Backend::default(),
            toasts: Toasts::default(),
            values: pages::Values::default(),
        }
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.applied != Some((self.dark, self.uk)) {
            let locale = if self.uk { Locale::Uk } else { Locale::En };
            apply(
                ctx,
                &Theme {
                    locale,
                    ..Theme::operator(self.dark)
                },
            );
            self.applied = Some((self.dark, self.uk));
        }
    }

    /// A panel clips its contents to the size it had in the frame before, so a top bar that
    /// changed its height (the first frame, a wrap) is laid out once more at once.
    fn keep_bar_height(&mut self, ctx: &egui::Context, height: f32) {
        if height != self.bar_height {
            self.bar_height = height;
            ctx.request_discard("the top bar changed its height");
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Operator UI · egui");
            ThemeToggle::new(&mut self.dark).show(ui);
            ui.checkbox(&mut self.uk, "Українська");
            ui.separator();
            ui.label("Next result");
            let items = [
                SegmentItem::text("Success"),
                SegmentItem::text("Error"),
                SegmentItem::text("Alternate"),
            ];
            let mut forced = match self.backend.forced {
                Forced::Success => 0,
                Forced::Error => 1,
                Forced::Alternate => 2,
            };
            ui.scope(|ui| {
                ui.set_width(operator_ui_egui::du(75.0));
                SegmentedControl::new(&items, &mut forced).show(ui);
            });
            self.backend.forced =
                [Forced::Success, Forced::Error, Forced::Alternate][forced.min(2)];
            ui.add(egui::Slider::new(&mut self.backend.latency_ms, 100..=4000).text("ms latency"));
        });
    }
}

impl Gallery {
    /// One frame of the gallery: the top bar, the page list and the current page.
    fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.apply_theme(&ctx);
        let bar = Panel::top("top").show(ui, |ui| self.top_bar(ui));
        self.keep_bar_height(&ctx, bar.response.rect.height());
        Panel::left("pages").show(ui, |ui| {
            for page in Page::ALL {
                ui.selectable_value(&mut self.page, page, page.title());
            }
        });
        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                pages::show(
                    ui,
                    self.page,
                    &mut self.values,
                    &mut self.backend,
                    &mut self.toasts,
                );
            });
        });
        let acted = self.toasts.show(&ctx);
        if !acted.is_empty() {
            self.toasts
                .message(operator_ui_egui::components::toast::Tone::Info, "Undone");
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 820.0])
            .with_title("Operator UI egui gallery"),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        "operator-ui-egui-demo",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            let mut gallery = Gallery::new();
            gallery.apply_theme(&cc.egui_ctx);
            Ok(Box::new(gallery))
        }),
    )
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;

    #[test]
    fn a_top_bar_that_changed_its_height_is_laid_out_again() {
        let mut harness = Harness::new_ui_state(
            |ui, (gallery, height, discards): &mut (Gallery, f32, usize)| {
                gallery.keep_bar_height(ui.ctx(), *height);
                *discards += usize::from(ui.ctx().will_discard());
            },
            (Gallery::new(), 41.0, 0),
        );
        harness.run_steps(3);
        assert_eq!(harness.state().2, 1, "only the first height is new");
        harness.state_mut().1 = 60.0;
        harness.run_steps(2);
        assert_eq!(harness.state().2, 2);
    }

    #[test]
    fn every_page_draws_in_both_modes() {
        for dark in [true, false] {
            for page in Page::ALL {
                let gallery = Gallery {
                    page,
                    dark,
                    ..Gallery::new()
                };
                let mut harness = Harness::builder()
                    .with_size(egui::vec2(1200.0, 820.0))
                    .build_ui_state(|ui, gallery: &mut Gallery| gallery.frame(ui), gallery);
                harness.run_steps(3);
                let shown = harness.query_all_by_label(page.title()).count();
                assert!(shown >= 2, "{page:?}: the list entry and the page heading");
            }
        }
    }
}
