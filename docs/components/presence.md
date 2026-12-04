# Presence

Wrapper that gives any content an enter and an exit transition.
It keeps the content mounted while the exit plays.

## Use

Use `Presence` to show or hide a panel, a button, a row, or any other content with a transition from [Motion](../foundations/motion.md#transitions).
Components that appear and disappear on their own, such as Dialog or Tooltip, already take `enter` and `exit`; do not wrap them in `Presence`.

## Geometry

| Property | Value |
| :--- | :--- |
| Root | A block `div` around a content `div`; it adds no spacing, border or background. |
| `expand` | The root becomes a one-row grid and the content clips while the height changes. |

## Behavior

* When `show` becomes true, the content mounts and plays the enter transition.
* With the default `show`, the content plays the enter transition when the component mounts.
* When `show` becomes false, the content plays the exit transition and unmounts after its duration; during the exit it ignores the pointer.
* Showing again during the exit cancels it.
* The default enter is a fade over `fade` (`150 ms`); the exit mirrors the enter.
* `auto` sides resolve to `bottom`.
* Transitions resolve in the order of [Motion](../foundations/motion.md#choosing-a-transition): the instance property, the application override for the family (`presence` by default), the default; then the motion mode.

## API

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `show` | bool signal | `true` | Shows or hides the content. |
| `enter` | `Transition` | fade, `150 ms` | Enter transition. |
| `exit` | `Transition` | as `enter` | Exit transition. |
| `family` | string | `presence` | Family name for application transition overrides. |
| `class` | string | none | CSS classes on the root element. |
| `style` | string | none | Inline CSS on the root element. |
| `children` | view | required | The content. |

`Transition` is built with `Transition::fade`, `fade_scale`, `fade_slide(side)`, `slide(side)`, `grow`, `expand` or `Transition::NONE`, each with a duration from the motion tokens.
`with_side` sets the side (`expand` with `Start` or `End` reveals the width), `with_delay` a delay, and `staggered(index)` the delay of item `index` in a group that enters one after another.
The application sets the motion mode and the family overrides with `provide_motion_settings`.

## Customization

Presence has no metric properties.

| Variable | Default | Use |
| :--- | :--- | :--- |
| `--op-tr-distance` | `2 DU` | Distance of `fade-slide`. |

`class` and `style` apply to the root `div`.

### Strings

`Presence` renders no user-facing or accessible text strings.

### Icons

`Presence` uses no icons.

## Accessibility

* Presence does not change the semantics of its content.
* Content hidden by Presence is removed from the page after its exit, so assistive technologies stop reading it.
* With reduced motion, movement is removed and only fades remain.

## Live examples

The demo page shows these examples:

* **Presets**: Pick a preset and a side, then hide and show the card. Grow scales out of the side; expand with start or end reveals the width.
* **Around any component**: Each chip is wrapped in its own Presence with the default fade.
* **Stagger**: Each row enters `stagger` (30 ms) after the previous one.
* **Motion settings**: The mode applies to the examples inside this box: full, reduced (fades only) or off.
