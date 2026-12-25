# components

One folder per component, named as its specification in `docs/components/`, behind a cargo feature.
Each module declares `SYNCED_TO`, the last change of its history it implements.

- `action_button/` - ActionButton: the text button with async feedback
- `button_group/` - ButtonGroup: joined buttons sharing a size and an action lock
- `checkbox/` - AsyncCheckbox: a checkbox that commits after its action succeeds
- `dialog/` - Dialog: the modal with an async confirm action
- `field/` - Field: the shell of text-like inputs with label, slots, hint and error
- `icon_button/` - IconButton: the square icon button with a tooltip
- `kbd/` - Kbd: keyboard keys and shortcuts
- `menu/` - Menu, MenuButton and ContextMenu: floating command lists and submenus
- `mod.rs` - the feature-gated module list
- `popover/` - Popover: the floating layer with viewport placement, transitions and dismissal
- `slider/` - Slider: a track and a thumb with steps, a tooltip and an async commit
- `segmented_control/` - SegmentedControl: one choice of a few segments, with async select
- `switch/` - AsyncSwitch: an on and off switch that commits after its action succeeds
- `text_field/` - TextField: a single-line input with async SAVE and a password reveal
- `theme_toggle/` - ThemeToggle: the day and night switch
- `toast/` - Toast: the host of transient messages
- `tooltip/` - Tooltip: the hint shown on hover and focus
- `value_fields/` - ParsedField and NumberField: inputs that parse typed text into a value
