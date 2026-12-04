# Swap

Replaces content with a transition when the value it shows changes.
The old content plays its exit while the new content plays its enter in the same place.

## Use

Use `Swap` when one area shows different content for different states, such as a machine state card, a tool number or a connection status.
Use [Presence](presence.md) to show or hide content, and [TabPanels](tab-panels.md) for panels of a tab bar.

## Geometry

| Property | Value |
| :--- | :--- |
| Root | A one-cell grid; the old and the new content overlap in that cell. |
| Size | The larger of the two contents while both are shown, then the new content. |

## Behavior

* The content shown when the component mounts appears without a transition.
* When the value changes, the new content plays the enter transition and the old content plays the exit transition at the same time, then the old content is removed.
* The default is a crossfade: a fade over `fade` (`150 ms`) for both; the exit mirrors the enter unless it is set.
* `auto` sides resolve to `bottom` for the enter and `top` for the exit, so a rolling value comes from below and leaves upwards.
* The old content ignores the pointer and is hidden from assistive technologies while it leaves.
* Transitions resolve in the order of [Motion](../foundations/motion.md#choosing-a-transition); the family is `swap`.

## API

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | signal | required | The value the content is built from; a different value replaces the content. |
| `content` | function of the value | required | Builds the content for a value. |
| `enter` | `Transition` | fade, `150 ms` | Enter transition of the new content, see [Motion](../foundations/motion.md#transitions). |
| `exit` | `Transition` | as `enter` | Exit transition of the old content. |
| `family` | string | `swap` | Family name for application transition overrides. |
| `class` | string | none | CSS classes on the root element. |
| `style` | string | none | Inline CSS on the root element. |

## Customization

Swap has no metric properties.

`class` and `style` apply to the root `div`.

### Strings

`Swap` renders no user-facing or accessible text strings.

### Icons

`Swap` uses no icons.

## Accessibility

* Swap does not change the semantics of its content.
* The leaving content has `aria-hidden="true"`, so assistive technologies read only the new content.
* With reduced motion, movement is removed and only fades remain.

## Live examples

The demo page shows these examples:

* **Crossfade**: The old card fades out while the new one fades in at the same place.
* **Rolling value**: A fade-slide: the old value leaves to the top, the new one comes from the bottom.
