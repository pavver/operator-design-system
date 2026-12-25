# value_fields

Value fields (`docs/components/value-fields.md`): inputs that parse typed text into a value.
So far ParsedField, the shared base, and NumberField; the pickers are not ported yet.

- `input.rs` - the frameless text input with the unit after it
- `mod.rs` - the module list and the SYNCED_TO of the family
- `number.rs` - NumberField: bounds, step, decimals, unit and steppers
- `number_text.rs` - parsing, formatting, stepping and clamping numbers as text
- `parsed.rs` - ParsedField: commit typed text on Enter or blur, roll back invalid input
- `steppers.rs` - the minus and plus buttons of a value field
- `tests.rs` - behaviour tests: commit, rollback, Escape, arrows, steppers, bounds
