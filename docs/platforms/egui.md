# egui

[egui/operator-ui-egui](../../egui/operator-ui-egui) is the component library for egui 0.38.
[egui/operator-ui-egui-demo](../../egui/operator-ui-egui-demo) is a native gallery that shows every ported component in its variants and states, in dark and light mode.
The library takes every value from [crates/operator-ui-tokens](../../crates/operator-ui-tokens); it defines no design value of its own.

## Gallery

```bash
cargo run -p operator-ui-egui-demo
```

The top bar switches dark and light mode and the Ukrainian strings.
It also sets the simulated backend: the next result (success, error, or alternating) and the latency.

## Usage

Install the font once and apply a theme whenever it changes.
The library embeds Cascadia Code from [assets/fonts](../../assets/fonts), the same file the web site serves.
Every component reads the theme from the egui context.

```rust
use operator_ui_egui::components::action_button::ActionButton;
use operator_ui_egui::core::button::ButtonProps;
use operator_ui_egui::{ActionResult, Theme, apply, install_fonts, icons};

// At start:
install_fonts(ctx);
apply(ctx, &Theme::operator(true));

// In a frame:
ActionButton::new("Save")
    .icon(&icons::SAVE)
    .on_click(|(), done| {
        std::thread::spawn(move || {
            // send the request here
            done.finish(ActionResult::Success);
        });
    })
    .show(ui);
```

`Theme` holds the palette, the locale (`En` or `Uk`), the text scale of the Type Unit, the motion mode, and optional lookups for strings and icons.
`apply` also styles what egui draws itself, such as panels, text edits and scroll bars.

### Async actions

egui has no async runtime, so an action receives a `Completer` instead of returning a future.
The action finishes it from any thread with an `ActionResult`; the control stays `Pending` until then.
A completer dropped without a result reports an error, so a control can never stay pending.
A newer request makes the older one stale through a `JobToken`, and the result of a stale request is ignored.
A control that is given an external `ControlState` shows that state instead of its own.

Checkbox, Switch and SegmentedControl take the value as `&mut`.
With an action they change it only after success; without one a click changes it at once.
Slider also takes `&mut f32`: it moves at once and rolls back when the commit fails.

### Fields

Every text-like input is built on the public `Field` shell.
`Field::new().label(..).show(ui, |ui| control)` lays out the label, the state-bordered box and the hint or error line around any control; the control owns the value.
The props every field shares (`label`, `hint`, `error`, `variant`, `state`, `enabled`, `metrics` and the six slots) come from the `FieldProps` builder trait, so they read the same on every field.
A slot is a `Slot`: an icon, a text, or `Slot::ui(|ui| ..)` with any egui content.
`FieldButton` is the square icon button that built-in field controls use; an application can put it in a slot too.

TextField takes the value as `&mut String`; NumberField takes `&mut Option<f64>`, which is `None` only when `allow_empty` lets the field be empty.
`ParsedField<T>` is the base of the value fields: a `format` and a `parse` function turn a value into text and back.
It commits on Enter or when focus leaves, rolls invalid text back with an error pulse, and reports the commit in `ValueResponse::committed`.

## Cargo Features

| Feature | Contents |
| :--- | :--- |
| `full` | Every ported component (default). |
| `<component>` | One component and the components it uses, named as on the web, for example `action-button` or `toast`. |

Ported components: `action-button`, `button-group`, `checkbox`, `dialog`, `field`, `icon-button`, `kbd`, `menu`, `popover`, `segmented-control`, `slider`, `switch`, `text-field`, `theme-toggle`, `toast`, `tooltip`, `value-fields`.
The `value-fields` feature holds ParsedField and NumberField so far; the pickers of that family are not ported yet, although its `SYNCED_TO` names the latest change of the family.
The shared primitives in `core` are always built, except the button and toggle parts, which come with the components that use them.

## Keeping Up With the Specifications

The design system keeps changing, so every component module declares the change of its history it implements:

```rust
pub const SYNCED_TO: &str = "2026-12-06-2100-solid-results";
```

The value is the file stem of a change in `docs/changes/<component>/`.
The shared primitives declare theirs in `core/mod.rs` for `docs/changes/primitives/`.
After an update of the design system, run:

```bash
scripts/egui-sync-status.py
```

It lists, per component, the change files newer than its `SYNCED_TO`, with their kind and summary, then the specifications that have no egui implementation yet.
It fails when a `SYNCED_TO` names a change that does not exist.
Port the listed changes, then move `SYNCED_TO` to the last one.

`SYNCED_TO` and `scripts/egui-sync-status.py` are the official way to track the egui implementation, as [porting](../porting.md#5-status-tracking) allows; the egui implementation does not add files to the change history.
A change file describes a change of the component itself and starts a review of its web examples; porting a component to egui changes neither.

## Customization

* Metric props are a metrics struct of `Metric` values in DU or TU, such as `ButtonMetrics` or `SegmentedMetrics`; an unset value keeps the design-system value.
  Toast and ButtonGroup have no metrics struct yet.
* Colors come from the `Palette` of the theme; its fields are public, so an application can derive its own palette.
  There are no per-component color variables.
* Strings resolve as the specification says: the prop, then the application's lookup, then the built-in text of the locale, then English; a key with no text shows the key itself.
* Icons resolve the same way through the icon lookup.
* There is no `class` or `style`, as [customization](../foundations/customization.md) states for egui.

## Deviations From the Web Library

* Slots are ported for the fields (`Slot`) and the Slider thumb; the other components have none yet, except `pending_content` of the buttons, which takes a text or an icon.
* ActionButton and IconButton: link mode opens the URL through `Context::open_url`.
  The accessible name changes to the loading, success or error string while the button shows that state.
* IconButton always shows its label as the tooltip; a tooltip with another text cannot replace it yet.
* Tooltip: there is no touch long press; it opens on hover and on keyboard focus.
  It is painted in the tooltip layer and has no accessibility node of its own.
* ButtonGroup sizes its buttons from the frame before, so a group settles on its second frame.
  The shared height only grows: it does not shrink after a label or the text scale gets smaller.
  A hovered or focused button is not raised above its neighbours.
* SegmentedControl: `before_options`, `after_options` and `option` slots are missing.
  An icon-only segment is named after its icon, since the specification gives it no accessible name.
* Switch: the thumb icon takes the track color.
* Checkbox, Switch and SegmentedControl have no `loading_label`: the spinner has no accessibility node of its own.
* Toast: the application owns the `Toasts` host and calls `show` once per frame; `show` returns the ids of toasts whose action was pressed.
  `enter` and `exit` transitions follow the motion mode only; per-toast transition props are missing.
* Dialog: the caller owns the `open` flag; the dialog clears it when it closes itself.
  `header` and `footer` slots are missing.
* Popover: the caller owns the `open` flag; the layer clears it when dismissed.
  It renders in an `egui::Area` (`Order::Foreground`, or `Order::Tooltip` when `passive`) without a separate overlay host.
  Application-level `family` transition overrides are not implemented; `enter` and `exit` accept a `Transition` directly and follow `Theme::motion`.
* Menu: `Menu::show`, `MenuButton::show` and `ContextMenu::show` return `Option<String>` with the chosen command id instead of taking an `on_select` callback.
  `ContextMenu` opens on right-click (`secondary_clicked`); egui has no built-in touch long press.
  `MenuButton` shows `ControlState::Selected` while open without `aria-haspopup` or `aria-expanded` attributes, which egui's `WidgetInfo` does not carry.
  The menu width bounds (`45 DU` to `80 DU`) come from the specification without tokens.
* The pending segment and the result pulse are drawn as egui strokes inside the bounds; the capsule of the Switch has its own segment path.
* Field: the visible label is an accessibility node of its own; TextField and NumberField give their input the label as its name, while a control passed to `Field::show` names itself.
  An outer slot taller than the box does not make the row taller: the row is as high as the box.
  Slots at the end of the box are placed by their width from the frame before; a change of that width lays the frame out again.
  The error pulse of a value field (`1000 ms`) and the lead with which SAVE starts hiding (`100 ms`) come from the specification; they have no token.
* Values the specifications give with no token are written as numbers where they are used: the SAVE width range (`12 DU` to `30 DU`); the Slider rail inset (`3 DU`), track height (`2 DU`), spinner (`3 DU`) and tooltip offset (`10 DU`); and the Slider fill and tick opacities (`35%`, `70%`, `40%`, `60%`).
* TextField: the input stays editable while a save runs, as the specification says; the web input turns read-only.
  The password input reports the password role and an empty value to accessibility.
* NumberField has no `icon_size` metric for its steppers yet.
  Invalid input is reported through the accessibility node's invalid flag, since egui's widget info has none.
* Slider: the `thumb` slot is a closure that paints into the thumb rectangle in the content color.
  egui has no cancelled pointer gesture; a drag ends with a release and a commit, unless the slider becomes disabled or pending during the drag, which cancels it and restores the committed value.
  The tooltip is painted in the tooltip layer and has no accessibility node of its own.
* An icon or ThemeToggle picture too large to rasterize is not drawn; the library reports it once through the `log` crate as a warning.
* The raised shadow is a mesh of rings that follows the falloff curve of [elevation](../foundations/elevation.md).

## Tests

```bash
cargo test -p operator-ui-egui -p operator-ui-egui-demo
```

Unit tests cover the primitives (job token, request cycle, state visual, segment path, shadow, strings) and the pure parts of components (number text, save cycle, slider arithmetic).
Component tests drive real frames through `egui_kittest` and check what the accessibility tree reports.
