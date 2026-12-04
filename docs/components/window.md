# Window

Window of any kind: a [TitleBar](title-bar.md) above the content, a large soft shadow, and a thin outline outside its edges.
It is the same look for a top-level window of the desktop and for a sub-window drawn inside an application, such as the floating windows of egui.

## Use

* Sub-windows that float inside an application window and can be moved, overlapped, or closed, such as tool windows, inspectors, and the windows of egui.
* Windows of a web desktop.
* The reference look for window manager decorations of top-level windows.

Use [Dialog](dialog.md) for a modal task that blocks the rest of the application; a Window is not modal.

## Geometry

| Property | Value |
| :--- | :--- |
| Title bar | [TitleBar](title-bar.md) across the full width. |
| Body | `background`, `text_primary`, no padding; the content decides its own spacing. |
| Frame | None: the content reaches the edges of the window. |
| Corner radius | `0 DU`. |
| Outline | `0.25 DU` outside the bounds: `accent` in the active window, `border_strong` in an inactive one. |
| Shadow | The raised shadow from [elevation.md](../foundations/elevation.md): `raised_shadow` (`18 DU`), even on every side; `shadow` at 45% at the edge in the active window and at 28% in an inactive one. |
| Size | Set by the platform or the caller; a maximized window fills its container, which is the screen for a top-level window and the application area for a sub-window. |
| Minimum size | `48 × 24 DU`, enough for the title bar with its buttons. |
| Resize zones | Invisible, `1.5 DU` wide just outside each edge, over the outline and the inner part of the shadow; the corner zones are `3 DU` long on each side and take precedence over the sides. No visible handle. |

## Exceptions

Window is a raised layer and follows [elevation.md](../foundations/elevation.md), with these exceptions:

* **Weaker inactive window.**
  An inactive window weakens its shadow to 28% and its outline to `border_strong`, so the active window stands out among overlapping windows.
* **Outline outside the bounds.**
  On a dark desktop a dark shadow is almost invisible, so the outline marks the edge of the window.
  It lies outside the bounds, so it never takes space from the content and never acts as a frame.
  The active window uses `accent`, the same color as the focus outline in [states.md](../foundations/states.md), because the active window is the one with keyboard focus.
* **No frame.**
  A window has no border inside its bounds, unlike other containers, so the title bar and the content fill it edge to edge.

A maximized window does not overlap other windows, so it has neither the shadow nor the outline.

## Behavior

* `active` switches the outline, the shadow strength, and the title bar between active and inactive colors over `state_color` (`150 ms`).
* `maximized` removes the outline and the shadow and makes the window fill its container.
* The window buttons, the double click on the title, and the drag handle come from [TitleBar](title-bar.md); Window passes its callbacks through.
* Window does not move or resize itself.
  The window manager, or for a sub-window the application, moves it from `on_drag_start` and resizes it from `on_resize_start`.

### Resizing

* Resizing is optional: the resize zones exist only when `on_resize_start` is set, and a maximized window has none.
* The pointer over a zone shows the resize cursor of that edge or corner.
* Pointer-down on a zone calls `on_resize_start` with the edge and the pointer event; the application captures the pointer and follows it until pointer-up.
* The grabbed edges follow the pointer and the opposite edges stay in place.
* The window never gets smaller than its minimum size; a left or top edge then stops instead of pushing the window.
* `ResizeEdge::resize` computes the new position and size from the geometry and the pointer offset at the start, and `window_min_size` reads the minimum size in pixels.
* Resizing has no keyboard control, as in window managers and egui.

## API

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `title` | string signal | required | Window title and accessible name. |
| `icon` | icon | none | Application icon in the title bar. |
| `active` | bool signal | `true` | Whether the window has focus. |
| `maximized` | bool signal | `false` | Fills the container without outline and shadow. |
| `on_minimize` | callback | none | Shows the minimize button. |
| `on_maximize` | callback | none | Shows the maximize or restore button. |
| `on_close` | callback | none | Shows the close button. |
| `on_drag_start` | callback with the pointer event | none | Pointer-down on the title area. |
| `on_resize_start` | callback with the edge and the pointer event | none | Pointer-down on a resize zone; shows the zones. |
| `children` | view | required | Body. |

The customization properties are optional and accept reactive values where indicated.

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `class`, `style` | reactive string | none | Root hooks. |
| `outline_width` | reactive DU metric | design-system value | Sets `--op-window-outline-width`. |
| `shadow_blur` | reactive DU metric | design-system value | Shadow width; sets `--op-window-shadow-blur`. |
| `min_width`, `min_height` | reactive DU metric | design-system value | Minimum size; sets `--op-window-min-width` and `--op-window-min-height`. |
| `resize_zone` | reactive DU metric | design-system value | Width of the resize zones; sets `--op-window-resize-zone`. |
| `leading` | `Slot` | none | Replaces the application icon in the title bar. |
| `actions` | `Slot` | none | Title bar content before the window buttons. |

The title bar strings, icons, metrics, and colors are customized through the `--op-title-bar-*` variables and the `title-bar.*` keys of [TitleBar](title-bar.md).

## Customization

`class` and `style` apply to the root element.
Metric props write the corresponding variables; an explicit `style` declaration wins.

| Metric prop | Unit | Variable | Default |
| :--- | :--- | :--- | :--- |
| `outline_width` | DU | `--op-window-outline-width` | `border` (`0.25 DU`) |
| `shadow_blur` | DU | `--op-window-shadow-blur` | `18 DU` |
| `min_width` | DU | `--op-window-min-width` | `48 DU` |
| `min_height` | DU | `--op-window-min-height` | `24 DU` |
| `resize_zone` | DU | `--op-window-resize-zone` | `1.5 DU` |

| Color variable | Default |
| :--- | :--- |
| `--op-window-background` | `background` |
| `--op-window-text` | `text_primary` |
| `--op-window-outline` | `accent` |
| `--op-window-outline-inactive` | `border_strong` |
| `--op-window-shadow` | `shadow` at 45% |
| `--op-window-shadow-inactive` | `shadow` at 28% |

| Slot | Place |
| :--- | :--- |
| `leading` | Replaces the application icon in the title bar. |
| `actions` | Title bar content before the window buttons. |
| default children | Body. |

## Platform Notes

| Platform | Implementation |
| :--- | :--- |
| Web | The `op-raised` shadow from [elevation.md](../foundations/elevation.md) with the outline as a zero-blur spread shadow above it; neither changes the layout. The resize zones are absolutely positioned elements outside the root. |
| Immediate-mode toolkits | Sub-windows, such as egui windows, use the window frame: no inner margin, no corner radius, the shadow from this specification, and the outline from this specification drawn as a line just outside the window edge (an egui `Stroke` around a rectangle grown by the outline width). Resizable windows use the toolkit's own resizing, with the grab width set to the resize zone and the minimum size from this specification. |
| Window manager themes | Image-based decorations, such as KWin Aurorae SVG themes, draw the shadow and the outline in the decoration padding outside the window, with gradients that follow the falloff curve of [elevation.md](../foundations/elevation.md). The window manager's own frame must be off, otherwise it adds a border around the content. |

## Accessibility

The root has the `group` role with the title as its name.
The title bar keeps its own accessibility, see [TitleBar](title-bar.md).
The resize zones are hidden from assistive technology.

## Live examples

The demo page shows these examples:

* **Overlapping windows**: Two overlapping windows: the active one has the accent outline and the stronger shadow. A maximized window has neither. Drag an edge or a corner to resize a window.
* **Customization**: Custom outline width, shadow blur and colors via CSS variables.
