# ButtonGroup

Container grouping related [ActionButton](action-button.md) and [IconButton](icon-button.md) controls with shared borders.
It creates visually cohesive command strips and segmented action bars.

## Use

Use `ButtonGroup` to bundle actions that belong to the same workflow, such as alignment controls, edit/preview modes, or zoom controls.
Do not use `ButtonGroup` for mutually exclusive single selections when [SegmentedControl](segmented-control.md) or [RadioGroup](radio-group.md) is intended.

## Geometry

| Property | Value |
| :--- | :--- |
| Gap | `0 DU` (`--op-button-group-gap`). |
| Overlap | `0.25 DU` negative margin on subsequent buttons so adjacent borders merge into one single standard border. |

## Behavior

* Adjacent buttons share their dividing borders.
* When focused or hovered, an active button is elevated above its siblings so its focus outline stays fully visible.
* In `spread` mode, each child expands equally to fill the full container width; in a `vertical` group every child takes the full width and keeps its height.
* All buttons of a row share one height: next to text buttons, an icon button takes the text button height and stays square.
* All buttons of a `vertical` group share one width, the width of the group; icon buttons also take the text button height.
* In `vertical` mode, buttons stack vertically with shared horizontal borders.
* `enabled` switches every [ActionButton](action-button.md) and [IconButton](icon-button.md) inside the group on or off.
* Each button keeps its own [Pending](../foundations/states.md), success and error feedback.
* With `exclusive` (the default), the other buttons of the group are disabled while one of them runs its action, and the group reports `aria-busy`; with `exclusive = false`, every button runs independently.

## API

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `vertical` | bool | `false` | Stacks buttons vertically. |
| `spread` | bool | `false` | Stretches buttons equally to fill width. |
| `label` | string | `button-group.label` | Accessible label for the group. |
| `gap` | DU | none | Gap between buttons in DU (`0 DU` by default). |
| `enabled` | bool signal | `true` | Switches every button of the group. |
| `exclusive` | bool | `true` | Blocks the other buttons while one runs its action. |
| `class` | string | none | CSS classes on the root element. |
| `style` | string | none | Inline CSS on the root element. |

## Customization

| Metric prop | Unit | Variable | Default |
| :--- | :--- | :--- | :--- |
| `gap` | DU | `--op-button-group-gap` | `0` |

`class` and `style` apply to the root `div`.

### Strings

| Key | Default |
| :--- | :--- |
| `button-group.label` | `"Button group"` |

### Icons

`ButtonGroup` uses no internal icons; children provide their own icons.

## Accessibility

`ButtonGroup` renders with `role="group"` and an accessible label (`aria-label`).
It sets `aria-disabled` while switched off and `aria-busy` while an exclusive action runs.

## Live examples

The demo page shows these examples:

* **Standard joined buttons**: Adjacent buttons share borders. While one action runs, the others wait.
* **Icon buttons group**: Joined icon actions with their own pending and result feedback.
* **Whole group switch**: One enabled prop turns every button of the group on or off.
* **Parallel actions**: With exclusive off, every button runs independently.
* **Spread mode**: Stretches buttons to fill available width.
* **Vertical mode**: Vertical stack sharing horizontal borders.
* **Customization**: A gap between the buttons instead of shared borders.
