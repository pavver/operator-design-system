# components

One folder per component, named as its specification in `docs/components/`, behind a cargo feature.
Each module declares `SYNCED_TO`, the last change of its history it implements.

- `action_button/` - ActionButton: the text button with async feedback
- `button_group/` - ButtonGroup: joined buttons sharing a size and an action lock
- `checkbox/` - AsyncCheckbox: a checkbox that commits after its action succeeds
- `dialog/` - Dialog: the modal with an async confirm action
- `icon_button/` - IconButton: the square icon button with a tooltip
- `kbd/` - Kbd: keyboard keys and shortcuts
- `mod.rs` - the feature-gated module list
- `segmented_control/` - SegmentedControl: one choice of a few segments, with async select
- `switch/` - AsyncSwitch: an on and off switch that commits after its action succeeds
- `theme_toggle/` - ThemeToggle: the day and night switch
- `toast/` - Toast: the host of transient messages
- `tooltip/` - Tooltip: the hint shown on hover and focus
