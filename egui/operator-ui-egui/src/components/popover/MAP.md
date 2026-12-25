# popover

`Popover` (`docs/components/popover.md`): the floating layer every menu-like component builds on.
Owns viewport placement, layer tree tracking, transitions and dismiss rules; no styling of child content.

- `mod.rs` - the `Popover` builder, slots and layer lifecycle
- `paint.rs` - surface fill, raised shadow, accent frame and transition transforms
- `placement.rs` - pure viewport-aware placement math, slide sides and grow origin
- `state.rs` - layer tree registry, enter/exit clock, dismiss rules and focus restoration
- `tests.rs` - placement, slide-shift and kittest checks for dismissal, nested layers, slots and passive mode
- `types.rs` - public anchor, placement, limit, transition, link, metrics and response types
