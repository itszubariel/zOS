# zOS site design

## Concept: pixel-true

zOS draws every pixel itself, so the page behaves like a framebuffer. One pixel unit (4px) is the grid. Surfaces have stepped pixel corners instead of soft rounded corners, outlines are hard 1px lines, shadows are solid offsets, not blurs. The page is laid out as a memory map: a rail on the left edge shows the current scroll position as a hex address.

The memorable thing is the hero: a live pixel field that boots in, and that the cursor paints on. The second is one scroll-pinned boot sequence (firmware to desktop). Everything else stays quiet and disciplined.

## Color (dark first)

| token | dark | light | use |
|---|---|---|---|
| canvas | #07080b | #f7f7f5 | page background |
| surface | #0d0f14 | #ffffff | panels |
| raised | #14171f | #eeeeea | inputs, hovers, code blocks |
| line | #1d212c | #dcdcd6 | hairlines |
| line-strong | #323849 | #bdbdb4 | hard outlines |
| fg | #e8ecf3 | #14151a | text |
| muted | #8b93a7 | #565b6b | secondary text |
| accent (ice) | #cfe3ff | #1e3a5f | the one accent: links, primary button, focus |
| pink, cyan, amber, ok, warn, danger | ice shades | ice shades | no other hues: these tokens are lighter and darker tints of the ice accent, kept so the names stay valid |

The site uses ice only. No green, red, teal or amber anywhere.

Tailwind color names stay: canvas, surface, raised, line, line-strong, fg, muted, primary, on-primary, accent, pink, cyan, amber, ok, warn, danger. Use semantic names only, never raw hex in components (exception: canvas code that cannot read CSS variables).

## Type

- Display: Bricolage Grotesque (variable: weight 500 to 800, optical size, width). Headlines are large, tight (-0.035em), weight 700 to 800. Tailwind: `font-display`.
- Text: Geist, 16 to 18px body, line-height 1.6, max 68ch.
- Code and addresses: Geist Mono, only for real code, hex, paths, terminal output. Not for decorative labels.
- Scale: 13, 15, 17, 22, 32, 48, 72, 120 (hero). Headings never all caps. No tracked-out uppercase labels anywhere.

## Layout

- 12 column grid, container max 1240px, 24px gutters, left aligned by default. Centered only for the final call to action.
- The address rail (fixed, left, visible at 1280px and up) replaces eyebrow labels. Sections do not get a small label above the heading.
- Asymmetric compositions: spans of 7/5, 8/4, 5/7. Never a row of three identical cards.
- Vertical rhythm: sections 128px apart on desktop, 80px on mobile.

## Surfaces

- `.pix` stepped corners (existing), `.pix-lg` for large panels. Borders 1px line, hard outline 1px line-strong on hover.
- Offset shadow: `box-shadow: 4px 4px 0 0 <accent at 18% alpha>` for raised interactive things. No blurred grey shadows.
- Cursor spotlight on panels: a radial glow that follows the pointer, accent at 10% alpha.

## Motion

- One orchestrated load sequence in the hero. One scroll-pinned boot sequence. Everything else: no entrance fade-and-slide on every section. Use reveal only where it explains something (a number counting up, a line typing out).
- Motion that answers an action (hover, press, open, copy) is welcome: pixel press (translate 2px), spotlight, scramble on link hover, magnetic primary button.
- Respect `prefers-reduced-motion`: no animation, no parallax, static final state.
- Animate `transform` and `opacity` only. Canvas loops pause when off screen and on hidden tab.

## Copy rules

- Sentence case. Plain verbs. Say what the thing is or does. No "revolutionary", "blazing", no emoji.
- Buttons say what happens: "Download the ISO", "Read the docs".
- Use real facts already in the repo content (version, lines, crates, features, known limits). Do not invent features or numbers. Keep the honesty section.
- No numbered markers unless the content is a real sequence (boot stages, release order).
- No ` · ` joined meta strings, no "WORD — fragment" labels, no trailing arrows on every link.

## Quality floor

Responsive from 360px. Visible keyboard focus (2px accent outline, 2px offset). Contrast at least 4.5:1 for text. Semantic headings (one h1 per page). Images have alt text. No layout shift on load.

## Engineering rules

- Next.js 16 App Router, React 19, Tailwind 4 (`@theme inline` in `src/app/globals.css`). No new npm dependencies.
- No code comments.
- Server components by default; `"use client"` only for interactivity.
- Only `src/app/globals.css` and `src/app/layout.tsx` are owned by the foundation work. Other work adds styles with Tailwind classes or its own CSS file next to its components.
