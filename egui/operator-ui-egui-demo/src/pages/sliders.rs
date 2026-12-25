//! Slider examples.

use eframe::egui::Ui;
use operator_ui_egui::components::slider::{Slider, SliderMetrics};
use operator_ui_egui::core::icon::paint_icon;
use operator_ui_egui::{ControlState, Icon, Metric, du, icons};

use super::example;
use crate::backend::Backend;

/// The values the slider examples edit.
#[derive(Debug)]
pub struct SliderValues {
    stepped: f32,
    smooth: f32,
    plain: f32,
    custom: f32,
}

impl Default for SliderValues {
    fn default() -> Self {
        Self {
            stepped: 4.0,
            smooth: 0.35,
            plain: 60.0,
            custom: 30.0,
        }
    }
}

pub fn sliders(ui: &mut Ui, values: &mut SliderValues, backend: &mut Backend) {
    ui.set_max_width(du(110.0));
    example(
        ui,
        "Interactive: drag or click; arrows step; the commit runs after release",
    );
    Slider::new(&mut values.stepped)
        .range(0.0, 10.0)
        .step(1.0)
        .label("Zoom")
        .on_commit(|_, done| backend.run(done))
        .show(ui);
    Slider::new(&mut values.smooth)
        .label("Opacity")
        .on_commit(|_, done| backend.run(done))
        .show(ui);
    example(ui, "Without a commit handler");
    Slider::new(&mut values.plain)
        .range(0.0, 100.0)
        .step(10.0)
        .label("Brush size")
        .show(ui);
    example(ui, "Static states: pending, success, error, disabled");
    for state in [
        ControlState::Pending,
        ControlState::Success,
        ControlState::Error,
        ControlState::Disabled,
    ] {
        let mut value = 6.0;
        Slider::new(&mut value)
            .range(0.0, 10.0)
            .step(2.0)
            .state(state)
            .label(format!("{state:?}"))
            .show(ui);
    }
    example(ui, "Customization: every metric prop and the thumb slot");
    Slider::new(&mut values.custom)
        .range(0.0, 50.0)
        .step(5.0)
        .label("Custom")
        .on_commit(|_, done| backend.run(done))
        .thumb(|ui, rect, color| {
            paint_icon(
                ui,
                Icon::system(&icons::EDIT),
                rect.center(),
                rect.width() / 2.0,
                color,
            );
        })
        .metrics(SliderMetrics {
            height: Metric::set(12.0),
            rail_inset: Metric::set(5.0),
            track_height: Metric::set(3.0),
            thumb_size: Metric::set(9.0),
            tick_size: Metric::set(1.5),
            dot_size: Metric::set(2.0),
            icon_size: Metric::set(5.0),
            spinner_size: Metric::set(5.0),
            tooltip_offset: Metric::set(13.0),
            tooltip_padding_x: Metric::set(2.5),
            tooltip_padding_y: Metric::set(1.0),
            font_size: Metric::set(16.0),
            line_height: Metric::set(20.0),
            focus_width: Metric::set(0.75),
            focus_offset: Metric::set(1.0),
            spinner_stroke: Metric::set(0.75),
            width: Metric::set(90.0),
        })
        .show(ui);
}
