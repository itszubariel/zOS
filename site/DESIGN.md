# zOS site design system

A black-and-white, terminal-adjacent look that matches the OS itself: near-black surfaces, a single periwinkle accent
(the same one the zOS desktop uses for focus and selection), monospaced labels and sharp, small radii. Dark is the
default; light is a switch in the header and is remembered in `localStorage`.

Direction: developer-tool sites that treat the product as the hero (a terminal, a screenshot) and keep everything else
quiet. The UXKIN reference library was not available in this session (it needs an account), so the direction comes from
the OS's own palette instead of from other sites.

## Colors

Every color is a CSS variable in `src/app/globals.css`, mapped to a Tailwind theme name. Markup uses the names, never
raw colors.

| Role | Tailwind name | Dark | Light |
| --- | --- | --- | --- |
| Page background | `canvas` | `#0a0b0f` | `#fafaf8` |
| Cards, header, code blocks | `surface` | `#11131a` | `#ffffff` |
| Hover rows, inline code, chips | `raised` | `#181b24` | `#f1f1ee` |
| Borders and dividers | `line` | `#262a36` | `#dcdcd6` |
| Stronger border, focus ring base | `line-strong` | `#3a3f50` | `#bdbdb4` |
| Body and heading text | `fg` | `#eceef4` | `#14151a` |
| Secondary text | `muted` | `#9ba1b3` | `#565b6b` |
| Primary button fill | `primary` | `#eceef4` | `#14151a` |
| Text on primary | `on-primary` | `#0a0b0f` | `#fafaf8` |
| Links, prompts, focus | `accent` | `#8f9bff` | `#4a57d6` |
| Success | `ok` | `#7ee2a8` | `#166a3e` |
| Warning | `warn` | `#f2c66d` | `#8a5a00` |
| Danger | `danger` | `#ff7a85` | `#c2303c` |

Contrast, measured (WCAG ratio against `canvas`, `surface` and `raised`):

| Pair | Dark | Light |
| --- | --- | --- |
| `fg` | 17.0 / 16.0 / 14.8 | 17.4 / 18.2 / 16.1 |
| `muted` | 7.6 / 7.2 / 6.7 | 6.5 / 6.8 / 6.0 |
| `accent` | 7.8 / 7.3 / 6.8 | 5.5 / 5.8 / 5.1 |
| `ok` | 12.5 / 11.8 / 10.9 | 6.4 / 6.6 / 5.9 |
| `warn` | 12.3 / 11.6 / 10.7 | 5.7 / 5.9 / 5.2 |
| `danger` | 7.8 / 7.4 / 6.9 | 5.3 / 5.5 / 4.9 |
| `on-primary` on `primary` | 17.0 | 17.4 |

All text pairs are above 4.5:1. `line` and `line-strong` are decoration only and never carry text.

## Type

Two families, both loaded with `next/font`: Geist for reading, Geist Mono for anything that belongs to the machine
(labels, eyebrows, code, the terminal, version numbers).

| Use | Size | Weight | Line height |
| --- | --- | --- | --- |
| Mono label, eyebrow | 13px | 500 | 1.4 |
| Small body, captions | 14px | 400 | 1.55 |
| Body | 16px | 400 | 1.65 |
| Lead paragraph | 18px to 20px | 400 | 1.6 |
| Section title | 28px to 40px (fluid) | 600 | 1.15 |
| Hero title | 40px to 72px (fluid) | 600 | 1.05, tracking -0.03em |

## Spacing, radius, shadow

- Spacing uses Tailwind's 4px scale. Sections are `py-20` on phones and `py-28` from `md`; content is capped at
  `max-w-6xl`; prose at `max-w-3xl`.
- Radius: `sm` 4px (buttons, chips), `md` 8px (cards, inputs), `lg` 12px (windows and screenshots). Nothing is a pill
  except status dots.
- Shadow: one soft `shadow-window` for floating windows (terminal, screenshots). Cards use a border and no shadow.

## Components

All live in `src/components` and use theme names only.

- **Button**: `primary` (filled, `bg-primary text-on-primary`), `secondary` (bordered `line-strong`, transparent) and
  `ghost` (text only, `raised` on hover). 40px high (`sm`: 32px), mono label, focus ring in `accent`, disabled at 50%.
- **Card**: `surface` with a `line` border and `md` radius; the interactive variant raises to `raised` on hover.
- **Section**: optional mono eyebrow, title and lead above its content.
- **Nav**: sticky, blurred `surface`, text links that turn `fg` when active, collapses into a menu below `md`.
- **Window**: a screenshot or terminal inside a chrome bar with three dots, `lg` radius and `shadow-window`.
- **Badge**: mono, `raised` background, with `ok`/`warn`/`danger`/`accent` tones.
- **Prose**: the markdown docs: headings with anchors, tables, code blocks on `surface`, inline code on `raised`.
