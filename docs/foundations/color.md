# Color

## Concept

The neutrals follow the gray workbench of modern code editors: flat, low-contrast surfaces that stay out of the way.
The signal colors are warm graphite tones: amber for focus and selection, teal for work in progress, green and red for results.
Blue is deliberately absent from the accent set.
Color always means something; there are no decorative colors.

The exact values live in [tokens.toml](../../tokens/tokens.toml) under `[themes.operator.dark]` and `[themes.operator.light]`.
That file is the single source of truth; this document explains the roles.

## Roles

### Surfaces

| Token | Dark | Light | Role |
| :--- | :--- | :--- | :--- |
| `background` | `#181818` | `#F8F8F8` | Application background. |
| `surface` | `#1F1F1F` | `#FFFFFF` | Controls, fields, cards. |
| `surface_alt` | `#141414` | `#F0F0F0` | Sunken areas: segment tracks, terminals. |
| `hover` | `#252525` | `#F4F4F4` | Hover background on pointer devices. |
| `pressed` | `#2A2A2A` | `#EBEBEB` | Pressed background. |
| `selection` | `#3A2F1F` | `#F5E6D0` | Selected background. |
| `disabled_surface` | `#1B1B1B` | `#F3F3F3` | Disabled background. |
| `overlay_scrim` | `#0000008C` | `#0000008C` | Dimmed backdrop behind modals and media. |
| `shadow` | `#000000` | `#00000080` | Color of every shadow; each component sets its own strength, so an alpha here weakens all shadows at once. The light palette halves it, because a shadow on a light background reads stronger. |

### Lines

| Token | Dark | Light | Role |
| :--- | :--- | :--- | :--- |
| `border` | `#595959` | `#D0D0D0` | Default outline. |
| `border_strong` | `#7B7B7B` | `#767676` | Pressed outline. |
| `divider` | `#2B2B2B` | `#E5E5E5` | Separators between rows. |
| `disabled_border` | `#2A2A2A` | `#E2E2E2` | Disabled outline. |

### Content

| Token | Dark | Light | Role |
| :--- | :--- | :--- | :--- |
| `text_primary` | `#D5D5D5` | `#3B3B3B` | Main text. |
| `text_secondary` | `#B7B7B7` | `#616161` | Secondary text, unselected options. |
| `text_disabled` | `#5A5A5A` | `#A0A0A0` | Disabled text, placeholders. |
| `icon` | `#C5C5C5` | `#424242` | Default icons. |
| `on_media` | `#FFFFFF` | `#FFFFFF` | Text and icons over media and scrims. |

### Signals

| Token | Dark | Light | Meaning |
| :--- | :--- | :--- | :--- |
| `accent` | `#F0A53A` | `#A35C00` | Focus, selection, the current value. Selected text is highlighted with `accent` at 30% opacity. |
| `pending` | `#6FB3C8` | `#2C7489` | Work in progress. |
| `success` | `#39BA00` | `#387E02` | Confirmed result. |
| `error` | `#FF7969` | `#BD2402` | Failed result, destructive action. |
| `warning` | `#DCC36A` | `#8A6D00` | Attention without failure. |
| `info` | `#83BED0` | `#2C7489` | Neutral information. |
| `status_live` | `#DC2626` | `#DC2626` | Active broadcast or recording indicator. |

### Solid fills

The resting fills are muted, so a result is the brightest fill on the screen.
The result fills are separate from `success` and `error`, which are light in the dark palette to be readable as text.

| Token | Dark | Light | Role |
| :--- | :--- | :--- | :--- |
| `solid_primary` | `#684E28` | `#BA8540` | Resting fill of `Primary` buttons. |
| `solid_danger` | `#6D3E39` | `#CE5B41` | Resting fill of `DangerSolid` buttons. |
| `on_solid` | `#D5D5D5` | `#FFFFFF` | Content on the resting fills. |
| `success_fill` | `#2E8B12` | `#387E02` | Solid fill of a confirmed result. |
| `error_fill` | `#C8281C` | `#BD2402` | Solid fill of a failed result, error counters and destructive swipe actions. |
| `on_result` | `#FFFFFF` | `#FFFFFF` | Content on `success_fill` and `error_fill`. |

## Contrast

Readable pairs are checked with [APCA](https://github.com/Myndex/apca-w3) lightness contrast `Lc`.
The `[contrast]` section of [tokens.toml](../../tokens/tokens.toml) sets the minimum `|Lc|` for each level and lists the pairs that must reach it in every palette.
The token generator fails when a pair is below its level; `cargo run -p operator-tokens -- --contrast` prints every measured pair.

| Level | Minimum `Lc` | Pairs |
| :--- | :--- | :--- |
| `body_text` | 75 | `text_primary` on surfaces, hover, pressed and selection; terminal text. |
| `content_text` | 60 | `text_secondary`; `warning` and `info` on surfaces; `warning` on its `15%` tint; `on_accent` on `accent`; `on_solid` and `on_result` on their fills; code. |
| `signal_text` | 50 | `success` and `error` on surfaces. A higher minimum turns both into pastels that are hard to tell apart in the dark palette. |
| `large_text` | 45 | Icons; code comments; `success` and `error` on their `15%` tint; `warning` on the `22%` and `30%` tints; `on_solid` on hovered and pressed fills. |
| `signal_active` | 40 | `success` and `error` on the `22%` and `30%` tints of hover and press. |
| `non_text` | 30 | `accent` and `border_strong` outlines; the `pending` segment. |
| `subtle` | 15 | `border`; disabled content. |

A mixed color is written `mix(<token> <percent>%, <token>)`, the same sRGB mix as CSS `color-mix`.
A new color role or a new pair of colors that must stay apart adds a rule.

## Rules

* A signal color appears only when its meaning applies.
  Amber never decorates; teal appears only while something is pending.
* Tinted backgrounds are the signal color at `15%` opacity composited over the surface.
  Pressed destructive buttons use `30%`.
  The slider fill uses `accent` at `35%` so the pending border stays visible over it.
* Status layers fade by opacity only.
  Their RGB channels never interpolate toward the base color, which prevents gray intermediate frames.
* Dark and light palettes have an identical key set.
  The token generator rejects a palette with missing or extra keys.
* Component-specific groups: `status_*` for [StatusBadge](../components/status-badge.md), `switch_*` for [AsyncSwitch](../components/switch.md), `term_*` for [ConsoleTerminal](../components/console-terminal.md), `syntax_*` for [CodeBlock](../components/code-block.md), and `toggle_*` for [ThemeToggle](../components/theme-toggle.md).
