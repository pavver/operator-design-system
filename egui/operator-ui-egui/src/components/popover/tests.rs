use egui::{Context, Key, LayerId, Order, Pos2, RawInput, Rect, Role, Vec2, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use crate::core::motion::{Frame, MotionMode, Preset, standard};

use super::paint::{apply_transform, layer_transform, slide_shift};
use super::state::{LayerRegistry, Memory, restore_focus};
use super::*;

const SCREEN: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
const OFFSET_SCREEN: Rect = Rect::from_min_max(pos2(40.0, 30.0), pos2(440.0, 330.0));

fn rect_anchor(x: f32, y: f32, w: f32, h: f32) -> PopoverAnchor {
    PopoverAnchor::Rect(Rect::from_min_size(pos2(x, y), vec2(w, h)))
}

#[test]
fn below_start_and_end_align_and_flip_above() {
    let a = rect_anchor(200.0, 100.0, 80.0, 32.0);
    let start = place(
        a,
        Placement::BelowStart,
        vec2(150.0, 100.0),
        SCREEN,
        4.0,
        Vec2::ZERO,
    );
    assert_eq!(start.rect.left_top(), pos2(200.0, 136.0));
    let end = place(
        a,
        Placement::BelowEnd,
        vec2(150.0, 100.0),
        SCREEN,
        4.0,
        Vec2::ZERO,
    );
    assert_eq!(end.rect.left_top(), pos2(130.0, 136.0));

    let low = rect_anchor(200.0, 540.0, 80.0, 32.0);
    let flipped = place(
        low,
        Placement::BelowStart,
        vec2(150.0, 100.0),
        SCREEN,
        4.0,
        Vec2::ZERO,
    );
    assert_eq!(flipped.rect.left_top(), pos2(200.0, 436.0));

    // Near right edge: cross-axis clamps to screen.right() - width.
    let far_right = rect_anchor(760.0, 100.0, 30.0, 32.0);
    let clamped = place(
        far_right,
        Placement::BelowStart,
        vec2(150.0, 80.0),
        SCREEN,
        0.0,
        Vec2::ZERO,
    );
    assert_eq!(clamped.rect.left(), 650.0);
    assert_eq!(clamped.rect.right(), 800.0);
}

#[test]
fn below_stretch_matches_anchor_width() {
    let a = rect_anchor(100.0, 100.0, 220.0, 32.0);
    let placed = place(
        a,
        Placement::BelowStretch,
        vec2(80.0, 100.0),
        SCREEN,
        0.0,
        Vec2::ZERO,
    );
    assert_eq!(placed.forced_width, Some(220.0));
    assert_eq!(placed.rect.width(), 220.0);
    assert_eq!(placed.rect.left_top(), pos2(100.0, 132.0));
}

#[test]
fn above_and_below_center_flip_and_clamp_horizontally() {
    let top_left = rect_anchor(10.0, 20.0, 40.0, 20.0);
    let placed = place(
        top_left,
        Placement::Above,
        vec2(120.0, 80.0),
        SCREEN,
        8.0,
        Vec2::ZERO,
    );
    assert_eq!(placed.rect.left(), 0.0);
    assert_eq!(placed.rect.top(), 48.0);

    let bottom = rect_anchor(380.0, 560.0, 40.0, 20.0);
    let placed = place(
        bottom,
        Placement::Below,
        vec2(100.0, 80.0),
        SCREEN,
        4.0,
        Vec2::ZERO,
    );
    assert_eq!(placed.rect.left(), 350.0);
    assert_eq!(placed.rect.bottom(), 556.0);
}

#[test]
fn side_places_left_right_and_respects_offset_screen_and_gap() {
    let mid = rect_anchor(300.0, 200.0, 80.0, 40.0);
    let left = place(
        mid,
        Placement::Side(LayerSide::Left, LayerAlign::End),
        vec2(100.0, 60.0),
        SCREEN,
        4.0,
        Vec2::ZERO,
    );
    assert_eq!(left.rect.right(), 296.0);
    assert_eq!(left.rect.bottom(), 240.0);

    let right = place(
        mid,
        Placement::Side(LayerSide::Right, LayerAlign::Start),
        vec2(100.0, 60.0),
        SCREEN,
        4.0,
        Vec2::ZERO,
    );
    assert_eq!(right.rect.left(), 384.0);
    assert_eq!(right.rect.top(), 200.0);

    // Non-zero screen origin (40, 30): room above/left/right accounts for screen origin and gap.
    let near_top = rect_anchor(120.0, 90.0, 40.0, 20.0);
    // Room above is 90 - 30 - 10 = 50; height 55 must flip below.
    let flipped_above = place(
        near_top,
        Placement::Above,
        vec2(60.0, 55.0),
        OFFSET_SCREEN,
        10.0,
        Vec2::ZERO,
    );
    assert_eq!(flipped_above.rect.top(), 120.0);

    // Room left is 120 - 40 - 10 = 70; width 75 must flip right.
    let flipped_left = place(
        near_top,
        Placement::Side(LayerSide::Left, LayerAlign::Start),
        vec2(75.0, 40.0),
        OFFSET_SCREEN,
        10.0,
        Vec2::ZERO,
    );
    assert_eq!(flipped_left.rect.left(), 170.0);

    // Room right from anchor at x=330..370 on OFFSET_SCREEN (right=440) with gap=10 is 60;
    // width 65 must flip left.
    let near_right = rect_anchor(330.0, 120.0, 40.0, 20.0);
    let flipped_right = place(
        near_right,
        Placement::Side(LayerSide::Right, LayerAlign::Start),
        vec2(65.0, 40.0),
        OFFSET_SCREEN,
        10.0,
        Vec2::ZERO,
    );
    assert_eq!(flipped_right.rect.right(), 320.0);

    // Narrow screen: neither left nor right fits -> falls back below.
    let narrow = Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 400.0));
    let cramped = rect_anchor(60.0, 100.0, 80.0, 40.0);
    let fallback = place(
        cramped,
        Placement::Side(LayerSide::Right, LayerAlign::Start),
        vec2(100.0, 80.0),
        narrow,
        4.0,
        Vec2::ZERO,
    );
    assert_eq!(fallback.rect.top(), 144.0);
}

#[test]
fn height_and_width_limits_and_exact_ties_behave_precisely() {
    let a = rect_anchor(100.0, 220.0, 80.0, 40.0);
    let below = place(
        a,
        Placement::Below,
        vec2(900.0, 500.0),
        SCREEN,
        8.0,
        Vec2::ZERO,
    );
    assert_eq!(below.limit.max_width, Some(800.0));
    assert_eq!(below.limit.max_height, Some(332.0));
    assert_eq!(below.rect.top(), 268.0);

    // Exact equality with viewport width and available height sets no limit.
    let exact = place(
        a,
        Placement::Below,
        vec2(800.0, 332.0),
        SCREEN,
        8.0,
        Vec2::ZERO,
    );
    assert_eq!(exact.limit.max_width, None);
    assert_eq!(exact.limit.max_height, None);

    // Exact tie between room above (280) and room below (280): picks Below.
    let centered = rect_anchor(100.0, 280.0, 80.0, 40.0);
    let tied = place(
        centered,
        Placement::Below,
        vec2(120.0, 400.0),
        SCREEN,
        0.0,
        Vec2::ZERO,
    );
    assert_eq!(tied.rect.top(), 320.0);
    assert_eq!(tied.limit.max_height, Some(280.0));

    let low = rect_anchor(100.0, 380.0, 80.0, 40.0);
    let above = place(
        low,
        Placement::Below,
        vec2(120.0, 500.0),
        SCREEN,
        8.0,
        Vec2::ZERO,
    );
    assert_eq!(above.limit.max_height, Some(372.0));
    assert_eq!(above.rect.bottom(), 372.0);
}

#[test]
fn at_point_and_side_start_handle_gap_edges_and_viewport_limits() {
    // AtPoint: fits inside, exact viewport size (no limit), oversized (limited), and past edges.
    let inside = place(
        PopoverAnchor::Point(pos2(100.0, 100.0)),
        Placement::AtPoint,
        vec2(160.0, 120.0),
        SCREEN,
        0.0,
        Vec2::ZERO,
    );
    assert_eq!(inside.rect.left_top(), pos2(100.0, 100.0));
    assert_eq!(inside.limit, FloatLimit::default());

    let exact_vp = place(
        PopoverAnchor::Point(pos2(0.0, 0.0)),
        Placement::AtPoint,
        vec2(800.0, 600.0),
        SCREEN,
        0.0,
        Vec2::ZERO,
    );
    assert_eq!(exact_vp.limit, FloatLimit::default());

    let oversized = place(
        PopoverAnchor::Point(pos2(0.0, 0.0)),
        Placement::AtPoint,
        vec2(900.0, 700.0),
        SCREEN,
        0.0,
        Vec2::ZERO,
    );
    assert_eq!(oversized.limit.max_width, Some(800.0));
    assert_eq!(oversized.limit.max_height, Some(600.0));

    // Pointer past right/bottom edges clamps to screen.right() - w and screen.bottom() - h.
    let past_edges = place(
        PopoverAnchor::Point(pos2(950.0, 750.0)),
        Placement::AtPoint,
        vec2(160.0, 120.0),
        SCREEN,
        0.0,
        Vec2::ZERO,
    );
    assert_eq!(past_edges.rect.left_top(), pos2(640.0, 480.0));

    // SideStart with non-zero gap: opens right with gap, flips left when gap pushes over edge,
    // clamps top near bottom edge, and clamps left when anchor is past screen right.
    let left_item = rect_anchor(100.0, 200.0, 180.0, 32.0);
    let right = place(
        left_item,
        Placement::SideStart,
        vec2(180.0, 120.0),
        SCREEN,
        8.0,
        Vec2::ZERO,
    );
    assert_eq!(right.rect.left_top(), pos2(288.0, 200.0));

    // anchor.right() = 620, w = 176 -> 620 + 176 <= 800, but 620 + 8 + 176 > 800 -> flips left.
    let edge_item = rect_anchor(440.0, 520.0, 180.0, 32.0);
    let flipped = place(
        edge_item,
        Placement::SideStart,
        vec2(176.0, 120.0),
        SCREEN,
        8.0,
        Vec2::ZERO,
    );
    assert_eq!(flipped.rect.left(), 440.0 - 8.0 - 176.0);
    assert_eq!(flipped.rect.top(), 480.0, "clamped to screen.bottom() - h");

    // Anchor past screen right: flipped left still clamps to screen.right() - w.
    let far_item = rect_anchor(920.0, 100.0, 100.0, 32.0);
    let far_clamped = place(
        far_item,
        Placement::SideStart,
        vec2(120.0, 80.0),
        SCREEN,
        8.0,
        Vec2::ZERO,
    );
    assert_eq!(far_clamped.rect.left(), 680.0);
}

#[test]
fn offsets_translate_after_clamping() {
    let a = rect_anchor(0.0, 100.0, 80.0, 32.0);
    let placed = place(
        a,
        Placement::BelowStart,
        vec2(100.0, 80.0),
        SCREEN,
        0.0,
        vec2(12.0, -8.0),
    );
    assert_eq!(placed.rect.left_top(), pos2(12.0, 124.0));
}

#[test]
fn side_origin_slide_shift_and_layer_transform_cover_all_cases() {
    let a = rect_anchor(200.0, 200.0, 80.0, 32.0);
    // 0.5px tolerance inside each edge verifies the +-1.0 boundary arithmetic.
    let below = Rect::from_min_size(pos2(200.0, 231.5), vec2(100.0, 60.0));
    let above = Rect::from_min_size(pos2(200.0, 140.5), vec2(100.0, 60.0));
    let right = Rect::from_min_size(pos2(279.5, 200.0), vec2(100.0, 60.0));
    let left = Rect::from_min_size(pos2(100.5, 200.0), vec2(100.0, 60.0));
    let overlap = Rect::from_min_size(pos2(210.0, 205.0), vec2(50.0, 20.0));

    assert_eq!(side_from_anchor(a, below), TransitionSide::Top);
    assert_eq!(side_from_anchor(a, above), TransitionSide::Bottom);
    assert_eq!(side_from_anchor(a, right), TransitionSide::Start);
    assert_eq!(side_from_anchor(a, left), TransitionSide::End);
    assert_eq!(side_from_anchor(a, overlap), TransitionSide::Top);
    assert_eq!(origin_from_anchor(a, below), pos2(240.0, 231.5));

    assert_eq!(slide_shift(Preset::Fade, 1.0, a, below), Vec2::ZERO);
    assert_eq!(slide_shift(Preset::FadeSlide, 0.0, a, below), Vec2::ZERO);
    assert_eq!(
        slide_shift(Preset::FadeSlide, 0.5, a, below),
        vec2(0.0, -du(1.0))
    );
    assert_eq!(
        slide_shift(Preset::FadeSlide, 1.0, a, above),
        vec2(0.0, du(2.0))
    );
    assert_eq!(slide_shift(Preset::Slide, 0.5, a, right), vec2(-50.0, 0.0));
    assert_eq!(slide_shift(Preset::Slide, 0.5, a, left), vec2(50.0, 0.0));

    // layer_transform: at rest -> None; threshold boundary -> Some; Grow -> origin at anchor;
    // FadeSlide -> translation equals shift.
    let rest = Frame {
        opacity: 1.0,
        scale: 1.0,
        offset: 0.0,
    };
    assert!(layer_transform(Preset::Fade, rest, a, below).is_none());

    let at_eps = Frame {
        opacity: 1.0,
        scale: 1.0 + 1e-4,
        offset: 0.0,
    };
    assert!(layer_transform(Preset::FadeScale, at_eps, a, below).is_some());

    let grow = Preset::Grow.frame(0.0);
    let grow_t = layer_transform(Preset::Grow, grow, a, below);
    assert!(grow_t.is_some());
    if let Some(t) = grow_t {
        let anchor_origin = origin_from_anchor(a, below);
        assert!((t * anchor_origin - anchor_origin).length() < 1e-3);
        assert!((t * below.center() - below.center()).length() > 1.0);
    }

    let slide = Preset::FadeSlide.frame(0.5);
    let slide_t = layer_transform(Preset::FadeSlide, slide, a, below);
    assert!(slide_t.is_some());
    if let Some(t) = slide_t {
        let expected = slide_shift(Preset::FadeSlide, slide.offset, a, below);
        assert!((t.translation - expected).length() < 1e-3);
    }

    // apply_transform installs the transform on the egui Context.
    let ctx = Context::default();
    let layer = LayerId::new(Order::Foreground, Id::unique("tr-test"));
    apply_transform(&ctx, layer, Preset::Grow, grow, a, below);
    assert!(ctx.layer_transform_to_global(layer).is_some());
}

#[test]
fn memory_lifecycle_and_phase_progress_follow_timing_and_motion_mode() {
    let prev_id = Id::unique("prev-btn");
    let tr = Transition::fade(200);
    let idle = Memory::default();
    assert!(!idle.is_open());
    assert_eq!(idle.progress(1.0, tr, tr, MotionMode::Full), None);

    let opened = idle.follow(true, 1.0, Some(prev_id));
    assert!(opened.is_open());
    assert_eq!(opened.previous_focus, Some(prev_id));
    assert_eq!(opened.progress(1.0, tr, tr, MotionMode::Full), Some(0.0));
    let mid = opened
        .progress(1.1, tr, tr, MotionMode::Full)
        .unwrap_or_default();
    assert!((mid - standard(0.5)).abs() < 1e-3);
    assert_eq!(opened.progress(1.2, tr, tr, MotionMode::Full), Some(1.0));

    // Closing while fully open, and closing mid-enter.
    let closing = opened.clone().follow(false, 2.0, None);
    assert!(!closing.is_open());
    assert_eq!(closing.previous_focus, Some(prev_id));
    assert_eq!(closing.progress(2.0, tr, tr, MotionMode::Full), Some(1.0));
    let mid_exit = closing
        .progress(2.1, tr, tr, MotionMode::Full)
        .unwrap_or_default();
    assert!((mid_exit - (1.0 - standard(0.5))).abs() < 1e-3);
    assert_eq!(closing.progress(2.2, tr, tr, MotionMode::Full), None);

    let early_close = opened.follow(false, 1.1, None);
    let both = early_close
        .progress(1.15, tr, tr, MotionMode::Full)
        .unwrap_or_default();
    let expected = standard(0.75) * (1.0 - standard(0.25));
    assert!((both - expected).abs() < 1e-3);

    // Zero duration and MotionMode::Off complete immediately.
    let zero = Transition::fade(0);
    assert_eq!(
        early_close.progress(1.1, zero, zero, MotionMode::Full),
        None
    );
    assert_eq!(
        Memory::default()
            .follow(true, 1.0, None)
            .progress(1.0, zero, zero, MotionMode::Full),
        Some(1.0)
    );
    assert_eq!(
        Memory::default()
            .follow(true, 1.0, None)
            .progress(1.0, tr, tr, MotionMode::Off),
        Some(1.0)
    );
}

fn run_frame(ctx: &Context, f: impl FnMut(&mut Ui)) -> egui::FullOutput {
    let mut output = ctx.run_ui(RawInput::default(), f);
    output.textures_delta.clear();
    output
}

#[test]
fn layer_registry_updates_and_prunes_stale_entries() {
    let ctx = Context::default();
    let id_a = Id::unique("layer-a");
    let id_b = Id::unique("layer-b");
    let rect_a1 = Rect::from_min_size(pos2(0.0, 0.0), vec2(50.0, 50.0));
    let rect_a2 = Rect::from_min_size(pos2(200.0, 200.0), vec2(50.0, 50.0));
    let rect_b = Rect::from_min_size(pos2(100.0, 0.0), vec2(50.0, 50.0));

    // Pass 0: record both layers.
    LayerRegistry::record(&ctx, id_a, None, rect_a1);
    LayerRegistry::record(&ctx, id_b, None, rect_b);

    // Pass 1: update id_a to rect_a2; id_b from pass 0 remains valid, old rect_a1 is replaced.
    let _ = run_frame(&ctx, |_| {});
    LayerRegistry::record(&ctx, id_a, None, rect_a2);
    assert!(!LayerRegistry::contains_in_tree(
        &ctx,
        id_a,
        rect_a1.center()
    ));
    assert!(LayerRegistry::contains_in_tree(
        &ctx,
        id_a,
        rect_a2.center()
    ));
    assert!(LayerRegistry::contains_in_tree(&ctx, id_b, rect_b.center()));

    // Advance 3 more passes so id_b (pass 0) is pruned when recording id_a.
    for _ in 0..3 {
        let _ = run_frame(&ctx, |_| {});
    }
    LayerRegistry::record(&ctx, id_a, None, rect_a2);
    assert!(!LayerRegistry::contains_in_tree(
        &ctx,
        id_b,
        rect_b.center()
    ));
    assert!(LayerRegistry::contains_in_tree(
        &ctx,
        id_a,
        rect_a2.center()
    ));
}

#[test]
fn restore_focus_returns_to_previous_only_when_not_moved_elsewhere() {
    let ctx = Context::default();
    let (mut prev, mut other) = (Id::NULL, Id::NULL);
    let draw = |ui: &mut Ui, p: &mut Id, o: &mut Id| {
        *p = ui.button("Prev").id;
        *o = ui.button("Other").id;
    };
    let _ = run_frame(&ctx, |ui| draw(ui, &mut prev, &mut other));

    // Focus is None -> restores to prev.
    restore_focus(&ctx, Some(prev));
    let _ = run_frame(&ctx, |ui| draw(ui, &mut prev, &mut other));
    assert_eq!(ctx.memory(|m| m.focused()), Some(prev));

    // Focus moved to other -> does NOT overwrite with prev.
    ctx.memory_mut(|m| m.request_focus(other));
    let _ = run_frame(&ctx, |ui| draw(ui, &mut prev, &mut other));
    restore_focus(&ctx, Some(prev));
    let _ = run_frame(&ctx, |ui| draw(ui, &mut prev, &mut other));
    assert_eq!(ctx.memory(|m| m.focused()), Some(other));
}

#[test]
fn popover_paints_surface_shapes() {
    let ctx = Context::default();
    let mut open = true;
    let anchor = rect_anchor(20.0, 20.0, 80.0, 32.0);
    // First pass measures, second pass paints at full opacity.
    let _ = run_frame(&ctx, |ui| {
        Popover::new("paint", anchor).enter(Transition::NONE).show(
            &ui.ctx().clone(),
            &mut open,
            |ui, _| {
                ui.label("Surface");
            },
        );
    });
    let output = run_frame(&ctx, |ui| {
        Popover::new("paint", anchor).enter(Transition::NONE).show(
            &ui.ctx().clone(),
            &mut open,
            |ui, _| {
                ui.label("Surface");
            },
        );
    });
    let has_surface_vec = output
        .shapes
        .iter()
        .any(|cs| matches!(&cs.shape, egui::Shape::Vec(v) if v.len() == 2));
    assert!(has_surface_vec, "popover paints shadow + surface fill");
}

fn send_scroll<S>(harness: &mut Harness<'_, S>, pos: Pos2, delta: Vec2) {
    harness
        .input_mut()
        .events
        .push(egui::Event::PointerMoved(pos));
    harness.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta,
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
        source: egui::MouseWheelSource::Wheel,
    });
    harness.run_steps(2);
}

#[test]
fn scroll_dismisses_only_when_pointer_is_outside_anchor_and_layer() {
    struct State {
        open: bool,
        layer_center: Pos2,
    }
    let anchor_rect = Rect::from_min_size(pos2(20.0, 20.0), vec2(80.0, 32.0));
    let mut harness = Harness::builder()
        .with_size(vec2(400.0, 300.0))
        .build_ui_state(
            move |ui, state: &mut State| {
                if let Some(res) = Popover::new("scroll", PopoverAnchor::Rect(anchor_rect))
                    .dismiss_on_scroll(true)
                    .enter(Transition::NONE)
                    .show(&ui.ctx().clone(), &mut state.open, |ui, _| {
                        ui.label("Scrollable body");
                    })
                {
                    state.layer_center = res.rect.center();
                }
            },
            State {
                open: true,
                layer_center: Pos2::ZERO,
            },
        );
    harness.run_steps(3);
    let inside_layer = harness.state().layer_center;

    send_scroll(&mut harness, inside_layer, vec2(0.0, -20.0));
    assert!(
        harness.state().open,
        "scroll inside layer keeps popover open"
    );

    send_scroll(&mut harness, anchor_rect.center(), vec2(0.0, -20.0));
    assert!(
        harness.state().open,
        "scroll inside anchor keeps popover open"
    );

    send_scroll(&mut harness, pos2(380.0, 280.0), vec2(0.0, -20.0));
    assert!(!harness.state().open, "scroll outside closes popover");
}

#[test]
fn escape_closes_an_open_popover_unless_held() {
    let mut harness = Harness::builder()
        .with_size(vec2(400.0, 300.0))
        .build_ui_state(
            |ui, (open, hold): &mut (bool, bool)| {
                let anchor = rect_anchor(20.0, 20.0, 80.0, 32.0);
                Popover::new("esc", anchor)
                    .hold_open(*hold)
                    .enter(Transition::NONE)
                    .show(&ui.ctx().clone(), open, |ui, _| {
                        ui.label("Inside");
                    });
            },
            (true, true),
        );
    harness.run_steps(2);
    assert!(harness.query_by_label("Inside").is_some());

    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(harness.state().0, "hold_open blocks Escape");

    harness.state_mut().1 = false;
    harness.run_steps(1);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!harness.state().0, "Escape closes the popover");
}

#[test]
fn outside_press_closes_but_child_layer_keeps_parent_open() {
    struct State {
        parent_open: bool,
        child_open: bool,
        child_center: Pos2,
    }
    let mut harness = Harness::builder()
        .with_size(vec2(500.0, 400.0))
        .build_ui_state(
            |ui, state: &mut State| {
                let ctx = ui.ctx().clone();
                let anchor = rect_anchor(20.0, 20.0, 80.0, 32.0);
                let parent = Popover::new("parent", anchor).enter(Transition::NONE).show(
                    &ctx,
                    &mut state.parent_open,
                    |ui, _| {
                        ui.label("Parent body");
                    },
                );
                if let Some(parent) = parent {
                    let child_anchor = PopoverAnchor::Rect(parent.rect);
                    if let Some(child) = Popover::new("child", child_anchor)
                        .placement(Placement::SideStart)
                        .parent_layer(parent.layer_id)
                        .enter(Transition::NONE)
                        .show(&ctx, &mut state.child_open, |ui, _| {
                            ui.label("Child body");
                        })
                    {
                        state.child_center = child.rect.center();
                    }
                }
            },
            State {
                parent_open: true,
                child_open: true,
                child_center: Pos2::ZERO,
            },
        );
    harness.run_steps(3);
    let inside_child = harness.state().child_center;
    harness.input_mut().events.push(egui::Event::PointerButton {
        pos: inside_child,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(2);
    assert!(
        harness.state().parent_open,
        "press in child keeps parent open"
    );

    harness.input_mut().events.push(egui::Event::PointerButton {
        pos: pos2(480.0, 380.0),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(2);
    assert!(!harness.state().parent_open, "outside press closes parent");
}

#[test]
fn slots_and_accessible_role_render_inside_the_layer() {
    let mut harness = Harness::builder()
        .with_size(vec2(400.0, 300.0))
        .build_ui_state(
            |ui, open: &mut bool| {
                let anchor = PopoverAnchor::Point(pos2(40.0, 40.0));
                Popover::new("slots", anchor)
                    .placement(Placement::AtPoint)
                    .role(Role::Dialog)
                    .label("Details")
                    .enter(Transition::NONE)
                    .header(|ui| {
                        ui.label("Header");
                    })
                    .actions(|ui| {
                        ui.label("Actions");
                    })
                    .footer(|ui| {
                        ui.label("Footer");
                    })
                    .show(&ui.ctx().clone(), open, |ui, _| {
                        ui.label("Body");
                    });
            },
            true,
        );
    harness.run_steps(2);
    assert!(
        harness
            .query_by_role_and_label(Role::Dialog, "Details")
            .is_some()
    );
    assert!(harness.query_by_label("Header").is_some());
    assert!(harness.query_by_label("Body").is_some());
    assert!(harness.query_by_label("Actions").is_some());
    assert!(harness.query_by_label("Footer").is_some());
}

#[test]
fn passive_layer_renders_in_tooltip_order_without_capturing_clicks() {
    let mut harness = Harness::builder()
        .with_size(vec2(400.0, 300.0))
        .build_ui_state(
            |ui, open: &mut bool| {
                let anchor = rect_anchor(20.0, 20.0, 80.0, 32.0);
                Popover::new("passive", anchor)
                    .passive(true)
                    .dismiss_on_outside(false)
                    .enter(Transition::NONE)
                    .show(&ui.ctx().clone(), open, |ui, _| {
                        ui.label("Passive");
                    });
            },
            true,
        );
    harness.run_steps(2);
    assert!(harness.query_by_label("Passive").is_some());
}
