# core

The shared primitives of `docs/porting.md`, section 2: units, palette, type, motion, states, painting.
Components build from these; nothing here knows a single component, except `button`, `group` and `toggle`.

- `action.rs` - async actions without a runtime: results, completers, job tokens, request mailboxes
- `border.rs` - the state border: outline colors, pending segment, result pulse, focus ring
- `button/` - what ActionButton and IconButton share: variants, props, input driving, body painting
- `elevation.rs` - the raised shadow and outline of floating layers
- `group.rs` - the ButtonGroup scope its member buttons read: lock, enabled, shared size
- `icon.rs` - system and custom icons, SVG rasterizing and the texture cache
- `keys.rs` - the arrow keys a focused control turns into a signed step
- `mod.rs` - the module list and the SYNCED_TO of the primitives
- `motion.rs` - easing curves, motion modes and transition presets
- `palette.rs` - the color palette of a theme, built from the tokens
- `press.rs` - the pressed ripple and the hover and press amounts
- `spinner.rs` - the spinner and the pending indicator
- `state.rs` - control states and their look over time: pending, result hold, fade
- `strings.rs` - locales and the built-in strings of every ported component
- `style.rs` - `apply`: the theme into egui's own style
- `surface.rs` - the painting target a component hands to the shared painters
- `test_log.rs` - a logger for tests that counts the warnings a test caused
- `text.rs` - laying out and painting text: truncated, wrapped, limited rows
- `theme.rs` - the theme: palette, locale, text scale, motion, the string and icon lookups, result icons
- `toggle.rs` - the commit-after-success cycle of Checkbox and Switch
- `typography.rs` - the Cascadia Code font from the shared `assets/fonts/`, and the type scale
- `units.rs` - DU and TU, stroke widths, and the unset-or-set `Metric`
