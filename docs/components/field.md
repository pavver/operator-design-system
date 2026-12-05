# Field

Shell shared by every text-like input: a label, a state-bordered box with slots, and a hint or error line.
TextField, SearchField, the value fields and Combobox are built on it, and an application can wrap its own control in it to look like a native field.

## Geometry

| Part | Value |
| :--- | :--- |
| Box height | `--op-field-height`, default `row_standard` (`10 DU`). |
| Box padding | `--op-field-padding-x` on both sides, default `pad_card`; none after a full-height trailing button. |
| Label | `caption` type in `text_secondary` above the box; `accent` while the box is focused. |
| Hint, error | `caption` type below the box; the error uses `error` and draws a standard `error` outline on the box. |
| Gaps | `--op-field-gap` between label, row and hint, default `gap_micro`; `--op-field-slot-gap` between the box and the `before`/`after` slots, default `gutter`. |
| Inner slots | `prepend` and `append` have no spacing of their own: with an element inside, the slot sits flush against the box edge and its content sizes itself, so a custom control can reach the border. An `Icon` gets a square cell `--op-field-slot-size` wide with the icon centered, like the reveal button. Text wrapped in `op-field-affix` keeps the box padding (`--op-field-padding-x`) towards the edge and `pad_tight` towards the control. Bare text without an element keeps the box padding and `pad_tight`. |

## Variants

| Variant | Look |
| :--- | :--- |
| `outlined` | `--op-field-background` (`surface`) with the state outline. |
| `borderless` | No background and no base outline while idle or disabled; focus and result outlines still show. For fields inside table cells, property rows and node rows. |

## Behavior

* The box shows the state of the control as described in [states.md](../foundations/states.md): focused, disabled, pending (run segment), success and error.
* An explicit `error` retains its outline in the borderless variant, including while idle or disabled.
* While the control is focused the outline shows focus (`accent`) instead of the error; the error text stays below the box and the error outline returns on blur.
* `error` replaces `hint`; both are announced (`role="alert"` for the error).
* The field never owns the value; the wrapped control does.

## API

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| children | view | required | The control, usually `<input class="op-field-input">`. |
| `state` | control state signal | required | State shown by the outline. |
| `label` | string | none | Text above the box. |
| `hint` | string | none | Text below the box. |
| `error` | string | none | Error text below the box. |
| `variant` | `outlined`, `borderless` | `outlined` | Box look. |
| `trailing` | bool signal | `false` | The box ends with a full-height button (no end padding). |
| `pending_run` | bool | `false` | Draws the pending run segment. |
| `role` | string | none | ARIA role of the box. |
| `box_class` | string | none | Extra class of the box, for components built on Field. |
| `metrics` | `FieldMetrics` | unset | Metric overrides, see below. |

## Customization

| Metric | Unit | Variable | Default |
| :--- | :--- | :--- | :--- |
| `height` | DU | `--op-field-height` | `row_standard` |
| `padding_x` | DU | `--op-field-padding-x` | `pad_card` |
| `slot_size` | DU | `--op-field-slot-size` | `row_standard` |
| `gap` | DU | `--op-field-gap` | `gap_micro` |
| `slot_gap` | DU | `--op-field-slot-gap` | `gutter` |
| `font_size` | TU | `--op-field-font-size` | `type_body_size` |

| Color variable | Default |
| :--- | :--- |
| `--op-field-background` | `surface` |
| `--op-field-text` | `text_primary` |

| Slot | Place |
| :--- | :--- |
| `prepend`, `append` | Inside the box, before and after the control, flush against the edge. Wrap text in `<span class="op-field-affix">`. |
| `before`, `after` | Outside the box, on the same row. |
| `label_slot` | Replaces the label. |
| `hint_slot` | Replaces the hint and error line. |

`class` and `style` apply to the root.

## Accessibility

* The wrapped control carries the accessible name; components built on Field use the visible `label` when it is set.
* The error line has `role="alert"`.

## Live examples

The Field demo shows label and hint, an error, a table of work offsets made of borderless fields (focus, an error and a disabled row), all four surrounding slots, inner slots with text and with icons, a borderless field with an outer button, an info IconButton with a HoverCard in the `after` slot, and a custom native slider control.
