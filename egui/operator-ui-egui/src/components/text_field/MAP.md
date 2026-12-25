# text_field

TextField (`docs/components/text-field.md`): a single-line input on the Field shell with async SAVE and a
password reveal toggle.

- `controls.rs` - the built-in buttons after the append slot: reveal toggle and SAVE
- `input.rs` - the frameless text input, masked and named for accessibility when a password
- `mod.rs` - the component, its strings, icons and metrics
- `save.rs` - the save cycle: when SAVE shows, its result holds and its new baseline
- `tests.rs` - behaviour tests: save, error, focus, reveal, external pending
