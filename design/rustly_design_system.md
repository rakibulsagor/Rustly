---
name: "Rustly"
description: "Minimal, flat, one-handed Android calculator and unit converter design system with dark-first surfaces and a crisp light counterpart."
---

## Overview

Rustly is a precision Android utility designed for effortless one-handed thumb reach in portrait orientation. Its visual language is **strictly flat and minimal**: zero gradients, zero drop shadows, crisp `20px` rounded geometry, `10px` keypad gutters, and `16px` screen margins. High-contrast sans-serif numerals with `tabular-nums` keep expressions and live results immediately scannable, while a warm `#FF8A00` accent anchors primary operators and active states.

## Colors

The palette pairs deep neutral slate surfaces (`#0F1115` canvas, `#1C1F26` cards and digit keys, `#2A2F3A` function keys) with a high-visibility `#FF8A00` accent. A matching light mode swaps the canvas to `#F5F6F8` and cards to `#FFFFFF` while preserving the exact `#FF8A00` accent.

- **Accent (`#FF8A00`):** Reserved for arithmetic operators, equals, active tab indicators, and primary toggles. Paired with `#0F1115` foreground text for high contrast.
- **Dark Surfaces:** `#0F1115` ground, `#1C1F26` cards and numeric keys, `#2A2F3A` secondary function keys, `#FFFFFF` primary text, `#8A8F98` muted expressions and labels.
- **Light Surfaces:** `#F5F6F8` ground, `#FFFFFF` cards and numeric keys, `#E4E7EE` secondary function keys, `#111318` primary text, `#5E6470` muted labels.

```yaml
colors:
  accent: "#FF8A00"
  on-accent: "#0F1115"
  accent-pressed: "#DC7600"
  accent-soft: "#FFEDE3"
  danger: "#BA1A1A"
  on-danger: "#FFFFFF"
  dark:
    background: "#0F1115"
    on-background: "#FFFFFF"
    card: "#1C1F26"
    on-card: "#FFFFFF"
    function-key: "#2A2F3A"
    on-function-key: "#FFFFFF"
    muted: "#8A8F98"
    border: "#2A2F3A"
  light:
    background: "#F5F6F8"
    on-background: "#111318"
    card: "#FFFFFF"
    on-card: "#111318"
    function-key: "#E4E7EE"
    on-function-key: "#111318"
    muted: "#5E6470"
    border: "#E4E7EE"
```

## Typography

**Red Hat Text** handles display numerals, headings, and keypad digits with clean geometric proportions and `tabular-nums` alignment. **Radio Canada Big** handles body copy, converter labels, and settings rows for crisp legibility at small sizes. **Spline Sans Mono** is reserved for programmer, subnet, and hash/Base64 outputs.

```yaml
typography:
  display-lg:
    fontFamily: "Red Hat Text"
    fontSize: 48px
    fontWeight: 600
    lineHeight: 54px
    letterSpacing: -0.5px
  display-lg-mobile:
    fontFamily: "Red Hat Text"
    fontSize: 32px
    fontWeight: 600
    lineHeight: 38px
    letterSpacing: -0.4px
  headline-md:
    fontFamily: "Red Hat Text"
    fontSize: 24px
    fontWeight: 500
    lineHeight: 30px
    letterSpacing: -0.2px
  title-lg:
    fontFamily: "Red Hat Text"
    fontSize: 20px
    fontWeight: 500
    lineHeight: 26px
    letterSpacing: 0px
  title-md:
    fontFamily: "Radio Canada Big"
    fontSize: 16px
    fontWeight: 600
    lineHeight: 22px
    letterSpacing: 0px
  body-md:
    fontFamily: "Radio Canada Big"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 20px
    letterSpacing: 0px
  label-md:
    fontFamily: "Radio Canada Big"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0.2px
  mono-md:
    fontFamily: "Spline Sans Mono"
    fontSize: 14px
    fontWeight: 500
    lineHeight: 20px
    letterSpacing: 0px
```

## Layout & Spacing

Designed for portrait Android handsets (`390px` viewport) with one-handed thumb ergonomics: interactive keypads and primary controls sit in the lower two-thirds of the screen, while read-only expressions and navigation tabs sit at the top. Outer screen padding is fixed at `16px` and grid/keypad gaps at `10px`.

```yaml
spacing:
  xs: 4px
  sm: 8px
  key-gap: 10px
  md: 12px
  page-pad: 16px
  lg: 20px
  xl: 24px
```

## Elevation & Depth

Strictly flat architecture with **no gradients and no drop shadows**. Visual hierarchy relies exclusively on solid surface stepping: ground (`#0F1115` / `#F5F6F8`) → cards and digit keys (`#1C1F26` / `#FFFFFF`) → function keys (`#2A2F3A` / `#E4E7EE`) → accent operators (`#FF8A00`).

## Shapes

Uniform `20px` corner radius across keypad buttons, converter tiles, value cards, and settings groups creates a cohesive, tactile Android aesthetic. Segmented tabs and small switches use full pill radii (`9999px`).

```yaml
rounded:
  sm: 12px
  md: 16px
  DEFAULT: 20px
  card: 20px
  key: 20px
  pill: 9999px
```

## Motion & Micro-interaction

Key presses respond instantaneously (`80ms`) via subtle background tint shifts and `scale(0.97)` feedback without layout shifts. Tab and sheet transitions decelerate smoothly (`200ms`).

```yaml
motion:
  key-press:
    duration: 80ms
    delay: 0ms
    timingFunction: ease-out
  tab-switch:
    duration: 200ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
```

## Voice & Content Strategy

Copy is terse, functional, and sentence-case. Converter categories use concise nouns (`Currency`, `Length`, `Mass`, `Hash/Base64`). Settings use clear action/state labels (`Haptic feedback`, `Lakh / Crore format`). Numbers always use `tabular-nums`, with `1,25,000` Indian grouping when Lakh/Crore mode is active.

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **List** → `@components/list.html` — `list-single`, `list-two-line`, `list-leading-icon`, `list-trailing-action`, `list-interactive`, `list-interactive-2`
- **Tabs** → `@components/tabs.html` — `tabs-horizontal`, `tabs-with-icon`
- **Toggle** → `@components/toggle.html` — `toggle-standard`, `toggle-label`, `toggle-description`

## Do's and Don'ts

- **Do** keep all surfaces 100% flat with zero CSS gradients and zero box shadows.
- **Do** use simple, uniform line icons (`Material Symbols Outlined` with `FILL 0`).
- **Do** place primary keypads and swap/action controls within comfortable one-handed thumb reach.
- **Don't** use rounded-full circular calculator keys; keep the `20px` squircle key radius.
- **Don't** add decorative borders around cards unless separating an active input state.
