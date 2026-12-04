//! Live examples for LoadingOverlay.

use crate::kit::Example;
use leptos::prelude::*;
use operator_ui::prelude::*;

pub fn loading_overlay() -> AnyView {
    let showing = RwSignal::new(false);

    view! {
        <Example
            title="Covering container"
            note="Blocks inputs while operation is pending."
            block=true
        >
            <div class="demo-stack demo-narrow">
                <div>
                    <ActionButton
                        text="Trigger 2s Operation"
                        on_click=AsyncAction::from(move |()| async move {
                            showing.set(true);
                            sleep_ms(2000).await;
                            showing.set(false);
                            ActionResult::Success
                        })
                    />
                </div>
                <div style="position:relative;padding:calc(var(--op-du) * 4);border:calc(var(--op-du) * 0.25) solid var(--op-border);background-color:var(--op-surface);">
                    <h4>"Container Subject to Loading"</h4>
                    <p style="margin-top:calc(var(--op-du) * 2);">
                        "This content and any inputs within are obscured and blocked while the overlay is showing."
                    </p>
                    <LoadingOverlay
                        showing=showing
                        label="Processing dataset..."
                    />
                </div>
            </div>
        </Example>
        <Example title="Customization" note="Spinner size and stroke, gap and label size at non-default values." block=true>
            <div style="position: relative; height: calc(var(--op-du) * 30);">
                <LoadingOverlay showing=Signal::stored(true) label="Homing…" spinner_size=12.0 spinner_stroke=1.0 gap=3.0 font_size=16.0/>
            </div>
        </Example>
    }
    .into_any()
}
