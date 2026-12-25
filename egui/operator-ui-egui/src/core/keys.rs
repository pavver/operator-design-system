//! Keyboard steps: the arrow keys a focused control turns into a signed step.

use egui::{Context, Key, Modifiers};

/// Which arrow keys step a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrows {
    /// Up increases, Down decreases.
    Vertical,
    /// Right increases, Left decreases.
    Horizontal,
    /// Right and Up increase, Left and Down decrease.
    Both,
}

/// The arrow keys pressed this frame as `+1`, `-1` or `0`; the keys are consumed.
pub fn arrow_steps(ctx: &Context, arrows: Arrows) -> i32 {
    ctx.input_mut(|input| {
        let mut up = false;
        let mut down = false;
        if matches!(arrows, Arrows::Vertical | Arrows::Both) {
            up |= input.consume_key(Modifiers::NONE, Key::ArrowUp);
            down |= input.consume_key(Modifiers::NONE, Key::ArrowDown);
        }
        if matches!(arrows, Arrows::Horizontal | Arrows::Both) {
            up |= input.consume_key(Modifiers::NONE, Key::ArrowRight);
            down |= input.consume_key(Modifiers::NONE, Key::ArrowLeft);
        }
        i32::from(up) - i32::from(down)
    })
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;

    use super::*;

    /// The steps one press of `key` gives.
    fn steps(arrows: Arrows, key: Key) -> i32 {
        let mut harness = Harness::new_ui_state(
            move |ui, total: &mut i32| *total += arrow_steps(ui.ctx(), arrows),
            0,
        );
        harness.run_steps(1);
        harness.key_press(key);
        harness.run_steps(1);
        *harness.state()
    }

    #[test]
    fn arrows_step_up_and_down() {
        assert_eq!(steps(Arrows::Vertical, Key::ArrowUp), 1);
        assert_eq!(steps(Arrows::Vertical, Key::ArrowDown), -1);
        assert_eq!(steps(Arrows::Vertical, Key::ArrowRight), 0);
        assert_eq!(steps(Arrows::Horizontal, Key::ArrowRight), 1);
        assert_eq!(steps(Arrows::Horizontal, Key::ArrowLeft), -1);
        assert_eq!(steps(Arrows::Horizontal, Key::ArrowUp), 0);
        assert_eq!(steps(Arrows::Both, Key::ArrowRight), 1);
        assert_eq!(steps(Arrows::Both, Key::ArrowLeft), -1);
        assert_eq!(steps(Arrows::Both, Key::Enter), 0);
    }
}
