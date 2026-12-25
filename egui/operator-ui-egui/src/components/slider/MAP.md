# slider

Slider (`docs/components/slider.md`): a track and a thumb with optional steps, a value tooltip and an async
commit after release.

- `drive.rs` - the input: outside changes, the commit result, the pointer and the arrow keys
- `mod.rs` - the component, its metrics, strings and accessible slider node
- `model.rs` - the arithmetic: snapping, fractions, ticks, key steps, value text and the glide of a jump
- `paint.rs` - painting the track, fill, ticks, thumb, focus ring and tooltip
- `tests.rs` - behaviour tests: click, commit, rollback, pending lock, keys, disabled, range
