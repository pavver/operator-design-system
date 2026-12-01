# Elevation

The page is flat: controls, rows, and cards lie on it without shadows.
Anything drawn above the page is a raised layer, and every raised layer looks the same: an `accent` outline and one even shadow.

## Raised Layers

| Layer | Components |
| :--- | :--- |
| Windows | [Window](../components/window.md) |
| Modal layers | [Dialog](../components/dialog.md), [ConfirmDialog](../components/confirm-dialog.md), [Sheet](../components/sheet.md), the category dialog of [ReactionPicker](../components/reaction-picker.md) |
| Anchored layers | Every [Popover](../components/popover.md): [Menu](../components/menu.md), [DropdownMenu](../components/dropdown-menu.md), [Combobox](../components/combobox.md), [Tooltip](../components/tooltip.md), [HoverCard](../components/hover-card.md), the tooltip of [MarqueeText](../components/marquee-text.md), the pickers of [value fields](../components/value-fields.md), [PopupEdit](../components/popup-edit.md), [ActionStack](../components/action-stack.md), the completion list of [CodeField](../components/code-field.md), and an anchored [MediaKeyboard](../components/media-keyboard.md) |
| Notifications | [Toast](../components/toast.md) |

A component that stays in the page flow is not a raised layer, even when it looks like a panel, for example a [MediaKeyboard](../components/media-keyboard.md) without an anchor or a [Banner](../components/banner.md).

## Outline

A raised layer is outlined with `accent`, `0.25 DU` wide.
The outline lies inside the bounds, like every border in [principles.md](principles.md).

* An inactive [Window](../components/window.md) uses `border_strong`, because only the active window has focus.
* A [Window](../components/window.md) draws its outline outside its bounds, because it has no frame.
* A [Toast](../components/toast.md) keeps its tone strip at the start edge inside the outline.

## Shadow

| Property | Value |
| :--- | :--- |
| Color | `shadow`. |
| Strength | `shadow` at 45% at the edge of the layer; 28% for an inactive [Window](../components/window.md). |
| Width | `raised_shadow` (`18 DU`) on every side. |
| Offset | None: the shadow is even on every side. |
| Corners | As dark as the sides, so the shadow has rounded outer corners while the layer stays sharp. |
| Falloff | Share of the edge strength at a share of the width: 100% at 0, 75% at 0.1, 45% at 0.25, 20% at 0.45, 6% at 0.7, 0% at 1. |

The shadow is a constant layer, not feedback: it never changes on hover, press, or focus.
Only an inactive window weakens it, together with its outline.
A maximized window does not overlap anything and has no shadow and no outline.

On a dark background the shadow is almost invisible, so the outline is what separates the layer there.
On a light background the shadow does that work.

The theme sets only the `shadow` color; every strength above is part of the rule.
An alpha in the `shadow` color weakens every shadow at once.
The light palette uses `#00000080`, half of the dark one, because a shadow on a light background reads stronger.

## Platform Notes

| Platform | Implementation |
| :--- | :--- |
| Web | The `op-raised` class draws three spread shadows that follow the falloff curve along the sides and around the corners: spread `0.43`, `0.06`, and `0.2` of the width, blur `0.48`, `0.07`, and `0.18`, at `47%`, `34%`, and `42%` of the edge color. A single blurred shadow is not used, because it fades to a quarter of its strength at the corners. |
| Window manager themes | Image-based decorations, such as KWin Aurorae SVG themes, draw the shadow with linear gradients along the sides and radial gradients at the corners, both with the falloff curve. |
| Immediate-mode toolkits | Toolkits such as egui draw the same shape: a rectangle shadow with the falloff curve on the sides and around the corners, and the outline as a line on the layer edge. |

## Customization

Each raised component exposes its shadow through its own variables, listed in its specification:

* `--op-<family>-shadow` sets the color at the layer edge.
* The `shadow_blur` metric prop sets the width.
* The `shadow_y` metric prop, where present, moves the shadow down; the default is `0 DU`.
