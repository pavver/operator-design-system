# field

Field (`docs/components/field.md`): the shell of every text-like input; the control inside owns the value.
It lays out the label, the state-bordered box with its slots, and the hint or error line.

- `button.rs` - FieldButton: the square icon button that sits in a field box
- `input.rs` - what the built-in inputs share: their shell, the error hold, leaving focus
- `mod.rs` - the Field shell, its variant, metrics and response
- `paint.rs` - the pure looks of the box: its state, outline and background
- `props.rs` - the props every field shares and the builder traits over them
- `slot.rs` - the slot content and the layout of inner, outer and end-aligned slots
- `tests.rs` - behaviour tests: focus, state, error line, outlines, slot offsets
