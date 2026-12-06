# Motion

Motion exists only to explain what happened.
The idle interface is still.

## Durations

All values are in milliseconds and live in the `[motion]` table of [tokens.toml](../../tokens/tokens.toml).

| Token | Value | Use |
| :--- | :--- | :--- |
| `state_color` | `150` | Color change between ordinary states. |
| `result_fade` | `500` | Exit fade of a Success or Error color. |
| `result_pulse_half` | `400` | Half period of the result border pulse. |
| `result_hold` | `800` | How long a component keeps its own result state. |
| `local_flash_icon` | `500` | Result icon phase of a button flash. |
| `local_flash_tail` | `300` | Colored label phase after the icon. |
| `pending_lap` | `2000` | One lap of the pending border segment. |
| `spinner_lap` | `900` | One turn of a spinner. |
| `pending_indicator_delay` | `700` | Pending time before a control replaces its content with the spinner. |
| `pending_indicator_fade` | `200` | Fade-in of the pending spinner. |
| `pending_handoff_delay` | `500` | Time the pending spinner turns in the center before it hands over to the border segment. |
| `pending_handoff` | `600` | Cross-fade from the pending spinner to the border segment and the content. |
| `segment_slide` | `150` | Sliding indicators and value jumps. |
| `dialog_enter` | `150` | Dialog and toast entry and exit. |
| `fade` | `150` | Fade of floating layers ([Popover](../components/popover.md) and the layers built on it) and of [Presence](../components/presence.md). |
| `panel_switch` | `150` | Enter of a [TabPanels](../components/tab-panels.md) panel. |
| `stagger` | `30` | Delay between the items of a group that enter one after another. |
| `tooltip_hide_delay` | `800` | Delay before a value tooltip hides. |
| `alarm_flash_half` | `250` | Half period of alarm flashing. |
| `tooltip_show_delay` | `500` | Hover time before a [Tooltip](../components/tooltip.md) opens. |
| `long_press` | `500` | Touch hold that counts as a long press. |
| `toast_duration` | `4000` | Visible time of a [Toast](../components/toast.md). |
| `toast_error_duration` | `8000` | Visible time of an error toast. |
| `sheet_slide` | `200` | [Sheet](../components/sheet.md) entry. |
| `expand` | `200` | Height change of a [Collapsible](../components/accordion.md). |
| `skeleton_lap` | `1500` | One sweep of the [Skeleton](../components/skeleton.md) highlight. |
| `search_debounce` | `300` | Typing pause before a [SearchField](../components/search-field.md) reports. |
| `overscroll_release` | `300` | Spring-back of [stretch overscroll](../components/scroll-area.md). |

## Curves

| Name | Definition | Use |
| :--- | :--- | :--- |
| Standard | `cubic-bezier(0.4, 0, 0.2, 1)` | Ordinary state colors, value jumps. |
| Smooth | `cubic-bezier(0.45, 0, 0.55, 1)` (smoothstep) | Result exit fades. |
| Linear | `linear` | Indicator slides, spinners, pending laps. |

## Rules

* Result colors appear instantly and leave with a `500 ms` smoothstep fade.
* Switching directly between Success and Error changes the color instantly, without a fade.
* Border, background, text, and icon transitions of one control start in the same frame.
* A movement that is undone (rollback) uses the same duration and curve as the movement that caused it.
* Movement follows the pointer exactly during a drag and never animates behind it.

## Transitions

An element that appears or disappears plays an enter or an exit transition.
Every component uses the same small set of presets, so the interface moves the same way everywhere and the platforms can port it as one interpolation.

### Presets

| Preset | Movement | Default for |
| :--- | :--- | :--- |
| `none` | Appears and disappears at once. | Reduced or disabled motion. |
| `fade` | Opacity. | Popover and the layers built on it (Tooltip, HoverCard), Presence. |
| `fade-scale` | Opacity and a scale from 95%. | Dialog. |
| `fade-slide` | Opacity and a short move from a side, `2 DU` by default (`--op-tr-distance`). | Toast, TabPanels (`1 DU`). |
| `slide` | A full move from a side, opacity unchanged. | Sheet. |
| `grow` | Opacity and a scale from 90% out of the anchor. | Layers that open from a control: Menu, DropdownMenu, Combobox, ActionStack, PopupEdit, the CodeField completion and the ValueField pickers. |
| `expand` | Height from zero; width from zero with the `start` and `end` sides. | Collapsible; Presence. |

* Presets use only opacity, translation, scale and height: no blur, no 3D, no overshoot.
* The side is `top`, `bottom`, `start`, `end` or `auto`.
  `auto` is chosen by the component: away from the anchor for layers, the sheet edge, the stack edge for toasts, the switch direction for tab panels; elsewhere it is `bottom`.
* A transition has a duration from a motion token and uses the standard curve.
* The exit mirrors the enter unless it is set separately, following the rule that a reversed movement uses the same duration and curve.
* While an exit plays, the element stays in place and ignores the pointer; opening it again cancels the exit.
* `expand` needs a wrapper that clips its content; components that cannot clip play it as `fade`.
  Along the width the content keeps its size and is revealed from its side.
* `grow` scales out of the point of the anchor nearest to the layer; without an anchor it scales out of its side, or its center for `auto`.
* A transition can start after a delay.
  Items of a group that enter one after another, such as the actions of an ActionStack, start `stagger` (`30 ms`) apart, beginning next to the control they open from.

### Choosing a transition

A component resolves the transition of each phase in this order:

1. The `enter` or `exit` property of the instance.
2. The application override for the component family, such as `tooltip`, `dialog` or `presence`.
3. The component default from its specification.

Then the motion mode applies:

| Mode | Effect |
| :--- | :--- |
| Full | Transitions as resolved. |
| Reduced | Movement and delays are removed: `fade-scale`, `fade-slide`, `slide` and `grow` become `fade`, `expand` becomes `none`. |
| Off | Every transition is `none`. |

* The application chooses the mode and the family overrides; the mode can change at runtime.
* By default the system reduced-motion preference turns Full into Reduced; the application can opt out.
* Continuous animations (spinners, pending laps, pulses, skeletons) are not transitions and keep their own rules.

### Any component

[Presence](../components/presence.md) adds an enter and an exit to any content, such as a panel, a button or a list row.
Components that appear and disappear on their own take `enter` and `exit` directly: Popover and its layers, Tooltip, Menu, HoverCard, Dialog, Sheet, Toast, TabPanels and Collapsible.
[Swap](../components/swap.md) replaces content with a crossfade when the value it shows changes.

