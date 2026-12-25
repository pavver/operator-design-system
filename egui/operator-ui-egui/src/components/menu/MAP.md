# menu

`Menu` (`docs/components/menu.md`): floating list of commands built on `Popover`.
Owns items, separators, icons, shortcuts, nested submenus, `MenuButton` and `ContextMenu`.

- `body.rs` - menu header, footer, scrollable list, separators and row interaction
- `keys.rs` - per-menu state and keyboard navigation (arrows, Enter, Space, Tab)
- `mod.rs` - the `Menu` builder, popover wiring and orchestration
- `model.rs` - `MenuItem`, `MenuAnchor`, `MenuMetrics` and pure item navigation helpers
- `rows.rs` - layout sizing and painting of individual menu item rows
- `submenu.rs` - recursive submenu hosting and slot propagation
- `tests.rs` - kittest checks for keyboard navigation, submenus, triggers and empty slot
- `triggers.rs` - `MenuButton` overflow trigger and `ContextMenu` right-click area
