# Menu

Floating list of commands.
It opens from an overflow button (⋮) or as a context menu at the pointer.

## Use

* Secondary commands that do not deserve a visible button.
* Commands for one item in a list or table, through a right click or a long press.
* For choosing a value use [DropdownMenu](dropdown-menu.md); a menu runs commands.

## Geometry

| Property | Value |
| :--- | :--- |
| Width | `45 DU` to `80 DU`, from the longest item. |
| Height | Content height, at most the viewport minus `8 DU`, then scrolls. |
| Padding | `1 DU` above and below the items. |
| Outline | The shared [Popover](popover.md) frame, `0.25 DU` `accent`, plus the [raised shadow](../foundations/elevation.md). |
| Item | At least `8 DU` tall, `2 DU` start and `3 DU` end padding. |
| Icon slot | `icon_small` (`4 DU`), kept empty for items without an icon so labels align. |
| Shortcut | `caption` style, `text_secondary`, at the end. |
| Separator | `0.25 DU` `divider` with `1 DU` above and below. |
| Header and footer | Item insets and a `0.25 DU` `divider` towards the items; the header has `gutter` (`2 DU`) vertical padding and bold text, the footer `pad_tight` (`1 DU`). |
| Submenu arrow | `chevron_right`, `4 DU`, `text_secondary`, at the end of an item with a submenu. |

## Items

* Default: `text_primary`, icon in `icon`.
* Danger: label and icon in `error`; place it last, after a separator.
* Disabled: `text_disabled`, cannot be chosen or focused.
* Hover: `hover` background.
* Keyboard focus: a `0.5 DU` `accent` ring inside the item and the `hover` background, as in [States](../foundations/states.md).

## Submenus

* An item with children (`MenuItem::submenu`) opens a submenu beside itself instead of running a command.
* The submenu opens on hover, a click or Arrow Right, top-aligned to the item, to the right or, without room, to the left.
* The item stays highlighted while its submenu is open; hovering another item closes it.
* Arrow Left closes the submenu and returns focus to its item.
* Picking a command at any level closes the whole menu chain; a press inside any submenu does not close its parents.
* Submenus nest; keep them at most two levels deep.
* Submenus take the metric props, colors and content slots of their menu, except `header` and `footer`, which frame only the root menu.

## Placement

* From a button: under the button, aligned to its end edge; above it when there is no room below.
* Context menu: at the pointer, shifted to stay inside the viewport.

## Behavior

* The menu and its submenus grow out of the control or the point they open from and shrink back when they close (`grow`, `150 ms`); the transition family is `menu`.
* Scrolling the page or another container outside the menu closes it; scrolling inside it does not.
* Opening moves focus to the first enabled item.
* Arrow keys move between enabled items and wrap.
* Enter or a click runs the item and closes the menu.
* Escape, Tab, a press outside, or a window resize closes it.
* The overflow button shows the `Selected` border while its menu is open; pressing it again closes the menu.
* Commands run synchronously from the menu's point of view.
  An async command shows its result elsewhere, for example in a [Toast](toast.md) or on the affected row.
* The menu is a [Popover](popover.md) layer: it mounts in the overlay host, so clipping or transformed ancestors never cut it.

## API

`MenuItem` fields: `id`, `label`, `icon`, `shortcut`, `danger`, `enabled`, `separator`.

| Component | Properties |
| :--- | :--- |
| `Menu` | `open`, `anchor` (below an element, at a point or beside an element), `items`, `on_select(id)`, `label`, `parent_layer` (set for submenus), `enter` and `exit` (`Transition`, default grow over `150 ms`, see [Motion](../foundations/motion.md#transitions)). |
| `MenuItem` | `new(id, label)`, `icon`, `shortcut`, `danger`, `disabled`, `separated`, `submenu(items)`. |
| `MenuButton` | `items`, `on_select(id)`, `icon` (`more_vert`), `label` (`"More actions"`), `size` (`8 DU`). |
| `ContextMenu` | `items`, `on_select(id)`, `children`: the area that opens the menu. |

The customization properties are optional and accept reactive values where indicated.

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `class`, `style` | reactive string | none | Root hooks. |
| `min_width` | reactive DU metric | design-system value | Sets `--op-menu-min-width`. |
| `max_width` | reactive DU metric | design-system value | Sets `--op-menu-max-width`. |
| `viewport_margin` | reactive DU metric | design-system value | Sets `--op-menu-viewport-margin`. |
| `shadow_y` | reactive DU metric | design-system value | Sets `--op-menu-shadow-y`. |
| `shadow_blur` | reactive DU metric | design-system value | Sets `--op-menu-shadow-blur`. |
| `gap` | reactive DU metric | design-system value | Sets `--op-menu-gap`. |
| `item_height` | reactive DU metric | design-system value | Sets `--op-menu-item-height`. |
| `padding_end` | reactive DU metric | design-system value | Sets `--op-menu-padding-end`. |
| `padding_start` | reactive DU metric | design-system value | Sets `--op-menu-padding-start`. |
| `icon_size` | reactive DU metric | design-system value | Sets `--op-menu-icon-size`. |
| `shortcut_font_size` | reactive TU metric | design-system value | Sets `--op-menu-shortcut-font-size`. |
| `padding_y` | reactive DU metric | design-system value | Sets `--op-menu-padding-y`. |
| `header_padding_y` | reactive DU metric | design-system value | Sets `--op-menu-header-padding-y`. |
| `font_size` | reactive TU metric | design-system value | Sets `--op-menu-font-size`. |
| `line_height` | reactive TU metric | design-system value | Sets `--op-menu-line-height`. |
| `max_height` | reactive DU metric | design-system value | Sets `--op-menu-max-height`. |
| `option` | `ScopedSlot<MenuItem>` | none | Scoped `MenuItem` content inside the existing menuitem button; preserves keyboard, disabled, danger, selection, and submenu behavior. |
| `empty` | `Slot` | none | Content when there are no items. |
| `before_options` | `Slot` | none | Content before the scrollable items. |
| `after_options` | `Slot` | none | Content after the scrollable items. |
| `header` | `Slot` | none | Content above the items, such as a title. |
| `footer` | `Slot` | none | Content below the items, such as a hint. |
| `label` | reactive string | `menu.label` | Accessible name of the menu. |
| `submenu_icon` | icon | `menu.submenu` | Submenu arrow override. |
| `MenuButton.icon` | icon | `menu.more` | Overflow icon override. |
| `MenuButton.label` | reactive string | `menu.more-actions` | Overflow button name. |
| `MenuButton.size` | DU | `row_compact` | Button size; writes `--op-menu-button-size`. |
| `ContextMenu.label` | reactive string | `menu.context` | Context menu name. |

## Customization

`class` and `style` apply to the floating menu layer; MenuButton and ContextMenu apply them to their trigger roots.
Metric props write the corresponding variables; an explicit `style` declaration wins.

| Metric prop | Unit | Variable | Default |
| :--- | :--- | :--- | :--- |
| `min_width` | DU | `--op-menu-min-width` | `45 DU` |
| `max_width` | DU | `--op-menu-max-width` | `80 DU` |
| `viewport_margin` | DU | `--op-menu-viewport-margin` | `margin_screen` |
| `shadow_y` | DU | `--op-menu-shadow-y` | `0 DU` |
| `shadow_blur` | DU | `--op-menu-shadow-blur` | `raised_shadow` (`18 DU`) |
| `gap` | DU | `--op-menu-gap` | `gutter` |
| `item_height` | DU | `--op-menu-item-height` | `row_compact` |
| `padding_end` | DU | `--op-menu-padding-end` | `pad_card` |
| `padding_start` | DU | `--op-menu-padding-start` | `gutter` |
| `icon_size` | DU | `--op-menu-icon-size` | `icon_small` (`4 DU`) |
| `shortcut_font_size` | TU | `--op-menu-shortcut-font-size` | `caption_size` |
| `padding_y` | DU | `--op-menu-padding-y` | `pad_tight` |
| `header_padding_y` | DU | `--op-menu-header-padding-y` | `gutter` (`2 DU`) |
| `font_size` | TU | `--op-menu-font-size` | `body_size` |
| `line_height` | TU | `--op-menu-line-height` | `body_line` |
| `max_height` | DU | `--op-menu-max-height` | `calc(100vh - var(--op-menu-viewport-margin, margin_screen) * 2)` |
| `MenuButton.size` | DU | `--op-menu-button-size` | `row_compact` |

| Color variable | Default |
| :--- | :--- |
| `--op-menu-background` | `surface` |
| `--op-menu-border` | `accent` |
| `--op-menu-shadow` | `shadow` at 45% |
| `--op-menu-text` | `text_primary` |
| `--op-menu-hover` | `hover` |
| `--op-menu-focus` | `accent` |
| `--op-menu-danger` | `error` |
| `--op-menu-disabled` | `text_disabled` |
| `--op-menu-icon` | `icon` |
| `--op-menu-secondary` | `text_secondary` |
| `--op-menu-divider` | `divider` |
| `--op-menu-pressed` | `pressed` |
| `--op-menu-ripple` | `ripple` |

| Slot | Place |
| :--- | :--- |
| `option` | Scoped `MenuItem` content inside the existing menuitem button; preserves keyboard, disabled, danger, selection, and submenu behavior. |
| `empty` | Content when there are no items. |
| `before_options` | Content before the scrollable items. |
| `after_options` | Content after the scrollable items. |
| `header` | Above the items, with the item insets and a divider below. |
| `footer` | Below the items, with the item insets, a divider above and `caption` `text_secondary` text. |

The metric variables, `class`, `style`, all menu slots, and the submenu icon override propagate to every submenu.
The `option` slot replaces row content only; keep it free of nested interactive controls.

### Strings

| Key | Default | Prop |
| :--- | :--- | :--- |
| `menu.label` | `Menu` | `label` |
| `menu.more-actions` | `More actions` | `MenuButton.label` |
| `menu.context` | `Context menu` | `ContextMenu.label` |

### Icons

| Key | Default | Prop |
| :--- | :--- | :--- |
| `menu.submenu` | `chevron_right` | `submenu_icon` |
| `menu.more` | `more_vert` | `MenuButton.icon` |

## Accessibility

`menu` with `menuitem` children; disabled items are marked `aria-disabled`.
The overflow button has `aria-haspopup` and `aria-expanded`.

## Live examples

The demo page shows these examples:

* **Overflow menu**: Opens under the button, aligned to its end edge. Arrow keys move, Escape closes.
* **Context menu**: Right-click inside the area.
* **Customization**: Metric and scoped content overrides apply to submenus too; the header and footer frame only the root menu.
* **Empty menu**: A menu without items shows its empty slot.
