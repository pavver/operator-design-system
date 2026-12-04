# TabPanels

Animated content containers synchronized with a selected tab index.

## Use

Use TabPanels together with [Tabs](tabs.md) to render tab content panels with smooth enter transitions.
It supports conditional mounting as well as keep-alive mode for preserving form state across switches.

## Geometry

| Property | Default metric | Variable |
| :--- | :--- | :--- |
| Padding | `0 DU` | `--op-tab-panels-padding` |

## Behavior

* Only the panel whose index matches the active selection value is visible.
* In animated mode, the panel that becomes active fades in with a `1 DU` move from below over `panel_switch` (`150 ms`). `enter` replaces it, see [Motion](../foundations/motion.md#transitions); `Auto` follows the switch direction: a later tab enters from the end, an earlier one from the start. By default the previous panel hides at once; with `exit` it plays its exit in the same place while the next panel enters, `Auto` leaving opposite to the entering side. The family is `tab-panels`.
* If `keep_alive` is false, inactive panels are unmounted from the DOM.
* If `keep_alive` is true, inactive panels remain mounted with `display: none`.

## API

### TabPanels

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | usize signal | required | Active tab index driving panel selection. |
| `animated` | bool signal | `true` | Enables animated transitions when changing panels. |
| `keep_alive` | bool | `false` | Keeps inactive panels mounted in the DOM. |
| `padding` | DU metric | none | Inner padding of the panels container. |
| `enter` | `Transition` | fade-slide, `150 ms` | Enter transition of the active panel, see [Motion](../foundations/motion.md#transitions). |
| `exit` | `Transition` | none | Exit transition of the previous panel; a fade gives a crossfade. |

### TabPanel

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | usize | required | Index corresponding to the tab item. |

## Customization

| Metric prop | Unit | Variable | Default |
| :--- | :--- | :--- | :--- |
| `padding` | DU | `--op-tab-panels-padding` | `0 DU` |

| Color variable | Default |
| :--- | :--- |
| `--op-tab-panels-background` | `transparent` |
| `--op-tab-panels-text` | `text_primary` |

## Accessibility

* Panels carry `role="tabpanel"` and `tabindex="0"`.
* Inactive keep-alive panels are hidden from assistive technology via `display: none`.

## Live examples

The demo page shows these examples:

* **Animated Tab Panels**: TabPanels driven by an existing Tabs component selection signal.
* **Crossfade**: With an exit, the previous panel fades out in the same place while the next one enters.
