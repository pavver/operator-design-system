# TitleBar

Top bar of a window, top-level or a sub-window inside an application, with the application icon, the window title, and the minimize, maximize, and close buttons.
It is the title bar of [Window](window.md) and can also stand alone, for example as the custom title bar of a frameless application window.

## Use

* The title bar of every window drawn with the design system, including window manager decorations.
* A custom title bar of a desktop application that hides the native one.
* The title bar of a sub-window inside an application, such as an egui window.

## Geometry

| Property | Value |
| :--- | :--- |
| Height | `row_compact` (`8 DU`). |
| Background | `surface` in the active window, `background` in an inactive one. |
| Corner radius | `0 DU`. |
| Application icon | `icon_large` (`6 DU`), centered vertically, `gutter` (`2 DU`) from the start edge. |
| Title | `body` style, start-aligned, one line with ellipsis, `gutter` (`2 DU`) after the icon. |
| Title color | `text_primary` in the active window, `text_disabled` in an inactive one. |
| Window buttons | `row_control` (`12 DU`) wide, full height, edge to edge at the end of the bar, no gap between them. |
| Close and minimize glyphs | `icon_large` (`6 DU`). |
| Maximize and restore glyphs | `icon_small` (`4 DU`). |
| Minimize glyph position | Lowered by `1.25 DU`, so its lower edge meets the lower edge of the maximize square. |

The two glyph sizes are deliberate.
Material `close` and `remove` fill about half of their box, `crop_square` and `filter_none` about three quarters, so these sizes make all four glyphs look equally large, about `3 DU`.

Without an application icon the title starts `gutter` (`2 DU`) from the start edge.

## Layout

```
[ ▣  Window title …                          ─     ▢     ✕ ]
 icon title                                  minimize maximize close
```

## Window Buttons

| State | Background | Glyph |
| :--- | :--- | :--- |
| `Idle` | None, the bar shows through. | `icon`; `icon_disabled` in an inactive window. |
| Hover | `hover` | `icon` |
| `Pressed` | `pressed` | `icon` |

The close button is a dangerous action and tints with `error` instead:

| State | Background | Glyph |
| :--- | :--- | :--- |
| Hover | `error` at 22% | `error` |
| `Pressed` | `error` at 30% | `error` |

Background and glyph colors change over `state_color` (`150 ms`).

Window buttons are an exception to the button rules in [states.md](../foundations/states.md): they draw no outline at rest or on hover and show no ripple.
They sit edge to edge like the buttons of native title bars, where an outline would draw lines between them, and window managers cannot draw a ripple.
Hover and press still follow the background colors of every other button, and the focus ring stays.

## Behavior

* A window button appears only when its callback is set, so a dialog window can show close alone.
* `maximized` replaces the maximize glyph and label with restore.
* A double click on the title area runs the maximize callback when it is set.
* The title area is the drag handle of the window.
  Pointer-down on it, outside the buttons, runs `on_drag_start`, so a frameless application can start a native window move.
* `active = false` switches the bar, the title, and the glyphs to the inactive colors; hover and press look the same as in the active window.
* The title truncates instead of pushing the buttons out.

## API

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `title` | string signal | required | Window title and accessible name of the bar. |
| `icon` | icon | none | Application icon drawn in `icon` color; the `leading` slot replaces it. |
| `active` | bool signal | `true` | Whether the window has focus. |
| `maximized` | bool signal | `false` | Shows restore instead of maximize. |
| `on_minimize` | callback | none | Shows the minimize button. |
| `on_maximize` | callback | none | Shows the maximize or restore button; also runs on a title double click. |
| `on_close` | callback | none | Shows the close button. |
| `on_drag_start` | callback with the pointer event | none | Pointer-down on the title area. |

The customization properties are optional and accept reactive values where indicated.

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `class`, `style` | reactive string | none | Root hooks. |
| `height` | reactive DU metric | design-system value | Sets `--op-title-bar-height`. |
| `button_width` | reactive DU metric | design-system value | Sets `--op-title-bar-button-width`. |
| `icon_size` | reactive DU metric | design-system value | Sets `--op-title-bar-icon-size`. |
| `padding_start` | reactive DU metric | design-system value | Sets `--op-title-bar-padding-start`. |
| `gap` | reactive DU metric | design-system value | Sets `--op-title-bar-gap`. |
| `glyph_size` | reactive DU metric | design-system value | Sets `--op-title-bar-glyph-size`. |
| `square_glyph_size` | reactive DU metric | design-system value | Sets `--op-title-bar-square-glyph-size`. |
| `minimize_offset` | reactive DU metric | design-system value | Sets `--op-title-bar-minimize-offset`. |
| `font_size` | reactive TU metric | design-system value | Sets `--op-title-bar-font-size`. |
| `line_height` | reactive TU metric | design-system value | Sets `--op-title-bar-line-height`. |
| `leading` | `Slot` | none | Replaces the application icon. |
| `actions` | `Slot` | none | Content between the title and the window buttons. |
| `minimize_label` | reactive string | `title-bar.minimize` | Minimize button accessible name. |
| `maximize_label` | reactive string | `title-bar.maximize` | Maximize button accessible name. |
| `restore_label` | reactive string | `title-bar.restore` | Restore button accessible name. |
| `close_label` | reactive string | `title-bar.close` | Close button accessible name. |
| `minimize_icon` | icon | `title-bar.minimize` | Minimize glyph. |
| `maximize_icon` | icon | `title-bar.maximize` | Maximize glyph. |
| `restore_icon` | icon | `title-bar.restore` | Restore glyph. |
| `close_icon` | icon | `title-bar.close` | Close glyph. |

## Customization

`class` and `style` apply to the root element.
Metric props write the corresponding variables; an explicit `style` declaration wins.

| Metric prop | Unit | Variable | Default |
| :--- | :--- | :--- | :--- |
| `height` | DU | `--op-title-bar-height` | `row_compact` (`8 DU`) |
| `button_width` | DU | `--op-title-bar-button-width` | `row_control` (`12 DU`) |
| `icon_size` | DU | `--op-title-bar-icon-size` | `icon_large` (`6 DU`) |
| `padding_start` | DU | `--op-title-bar-padding-start` | `gutter` (`2 DU`) |
| `gap` | DU | `--op-title-bar-gap` | `gutter` (`2 DU`) |
| `glyph_size` | DU | `--op-title-bar-glyph-size` | `icon_large` (`6 DU`) |
| `square_glyph_size` | DU | `--op-title-bar-square-glyph-size` | `icon_small` (`4 DU`) |
| `minimize_offset` | DU | `--op-title-bar-minimize-offset` | `1.25 DU` |
| `font_size` | TU | `--op-title-bar-font-size` | `body_size` |
| `line_height` | TU | `--op-title-bar-line-height` | `body_line` |

| Color variable | Default |
| :--- | :--- |
| `--op-title-bar-background` | `surface` |
| `--op-title-bar-background-inactive` | `background` |
| `--op-title-bar-text` | `text_primary` |
| `--op-title-bar-text-inactive` | `text_disabled` |
| `--op-title-bar-icon` | `icon` |
| `--op-title-bar-icon-inactive` | `icon_disabled` |
| `--op-title-bar-hover` | `hover` |
| `--op-title-bar-pressed` | `pressed` |
| `--op-title-bar-danger` | `error` |

| Slot | Place |
| :--- | :--- |
| `leading` | Replaces the application icon. |
| `actions` | Between the title and the window buttons. |

### Strings

| Key | Default | Prop |
| :--- | :--- | :--- |
| `title-bar.minimize` | `Minimize` | `minimize_label` |
| `title-bar.maximize` | `Maximize` | `maximize_label` |
| `title-bar.restore` | `Restore` | `restore_label` |
| `title-bar.close` | `Close` | `close_label` |

### Icons

| Key | Default | Prop |
| :--- | :--- | :--- |
| `title-bar.minimize` | `remove` | `minimize_icon` |
| `title-bar.maximize` | `crop_square` | `maximize_icon` |
| `title-bar.restore` | `filter_none` | `restore_icon` |
| `title-bar.close` | `close` | `close_icon` |

## Platform Notes

| Platform | Implementation |
| :--- | :--- |
| Web | A row of real buttons; the bar itself only reports pointer-down and double click. |
| Window manager themes | The bar is drawn by the window manager from images, for example KWin Aurorae SVG themes; the window title uses the system title font, which should be set to Cascadia Code. |

## Accessibility

The root has the `group` role and the title as its name.
Window buttons are buttons with their labels as accessible names and take keyboard focus with the regular focus ring.
The application icon is decorative.

## Live examples

The demo page shows these examples:

* **Variants**: Hover the buttons: close tints with error, the others with hover. Double-click the title to maximize.
* **Customization**: Custom metrics, colors via CSS variables, translated strings and replaceable icons.
