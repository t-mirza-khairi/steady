---
name: Steady
description: A bright, friendly desktop study tracker with a blue accent, color-coded categories and system type
colors:
  bg: "#f8fafc"
  bg-dark: "#10151e"
  surface: "#ffffff"
  surface-dark: "#19212e"
  border: "#e2e8ef"
  border-dark: "#2d394b"
  text: "#101828"
  text-dark: "#e8edf5"
  muted: "#55606e"
  muted-dark: "#a5b1c2"
  accent: "#2563eb"
  accent-dark: "#8ab4ff"
  accent-soft: "#e6effd"
  accent-soft-dark: "#21345a"
  danger: "#b42318"
  danger-dark: "#ff9b87"
  danger-soft: "#fdece9"
  danger-soft-dark: "#41241e"
  safe: "#17603f"
  safe-dark: "#84dcb2"
  safe-soft: "#dff8eb"
  safe-soft-dark: "#17372a"
  alert-icon: "#b8691b"
  alert-icon-dark: "#f0b469"
  pill: "#eef8fe"
  pill-dark: "#1b2f45"
  pill-border: "#c4dbea"
  pill-border-dark: "#35506b"
  on-pill: "#28485a"
  on-pill-dark: "#bcd6ea"
  lead-ink: "#1b3550"
  lead-ink-dark: "#dbe8f7"
  nav-dot: "#7dc0ff"
  math: "#e2f0fe"
  math-dark: "#17324a"
  on-math: "#1b628c"
  on-math-dark: "#9fd0f5"
  report: "#fef2c9"
  report-dark: "#3d3315"
  on-report: "#80560a"
  on-report-dark: "#f0cf74"
  theory: "#dfe8fb"
  theory-dark: "#263259"
  on-theory: "#3450a0"
  on-theory-dark: "#b3c4fa"
  rust: "#fdecd4"
  rust-dark: "#43291a"
  on-rust: "#a3470c"
  on-rust-dark: "#f7b585"
  video: "#cef9ef"
  video-dark: "#14392f"
  on-video: "#0b685a"
  on-video-dark: "#7fe0c8"
  wash-sun: "#fbeed8"
  wash-sun-dark: "#2a241c"
  wash-sea: "#dcf1ef"
  wash-sea-dark: "#12292b"
  wash-sky: "#e0f0ff"
  wash-sky-dark: "#14253d"
  accent-fill: "#2357e3"
  accent-fill-end: "#2143b3"
  on-accent: "#ffffff"
typography:
  display:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "56px"
    fontWeight: 600
    lineHeight: 1.15
  headline:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "26px"
    fontWeight: 700
    lineHeight: 1.25
    letterSpacing: "-0.01em"
  figure:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 600
    lineHeight: 1.5
  lead:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "28px"
    fontWeight: 700
    lineHeight: 1.25
    letterSpacing: "-0.01em"
  title:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 600
    lineHeight: 1.5
  control-large:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "17px"
    fontWeight: 600
    lineHeight: 1.5
  body:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.5
rounded:
  bar: "4px"
  control: "8px"
  card: "12px"
  card-lead: "14px"
  pill: "999px"
spacing:
  label: "4px"
  list: "8px"
  row: "10px"
  form: "14px"
  stack: "18px"
  card: "22px 24px"
components:
  button-primary:
    backgroundColor: "{colors.accent-fill}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.control}"
    padding: "7px 14px"
  button-primary-large:
    backgroundColor: "{colors.accent-fill}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.control}"
    padding: "15px"
  button-default:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.control}"
    padding: "7px 14px"
  button-quiet:
    textColor: "{colors.muted}"
    rounded: "{rounded.control}"
    padding: "7px 14px"
  nav-item-active:
    backgroundColor: "{colors.accent-fill}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.control}"
    padding: "7px 14px"
  card:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.card}"
    padding: "22px 24px"
  input:
    backgroundColor: "{colors.bg}"
    textColor: "{colors.text}"
    rounded: "{rounded.control}"
    padding: "7px 10px"
  alert:
    backgroundColor: "{colors.danger-soft}"
    textColor: "{colors.danger}"
    rounded: "{rounded.control}"
    padding: "10px 14px"
---

# Design System: Steady

## Overview

**Creative North Star: "The Bright Study Desk"**

White cards on a page washed with faint sun, sea and sky colors. One card leads: today's first step, with an illustration and a full-width blue button. The owner supplied a reference picture for this look on 26 December 2026; it replaces the earlier flat, neutral design.

The picture's search box, bell, profile and settings were left out at the owner's request, because the app has no such functions. The app was renamed from Pelacak Belajar to Steady on 26 December 2026.

**Key Characteristics:**
- White cards on a soft color wash
- Blue for actions, selection and data
- One fixed color for each study category
- Outline icons beside navigation and card titles
- Light and dark modes with matching roles

## Colors

Frontmatter names match the CSS custom properties in `src/styles.css`. Entries ending in `-dark` are the dark values of the same property, set with `light-dark()`.

- **Action:** `accent-fill` to `accent-fill-end` is the gradient on main buttons, with `on-accent` text. `accent-fill` alone fills the current page in the sidebar. `accent` is for links, icons, bars, focus outlines and the selected category's border. `accent-soft` backs badges and hovered quiet buttons.
- **Categories:** `math`, `report`, `theory`, `rust` and `video` are chip backgrounds, each with an `on-` text color. They always mean that category.
- **Status:** `danger` is for due today, overdue, "Perlu diulang" and errors. `safe` is only for "Semua aman". `alert-icon` is the bell beside "Tugas mendesak".
- **First step:** `pill`, `pill-border` and `on-pill` color its label, `pill-border` also outlines the card, and `lead-ink` is the step text. `nav-dot` marks the current page.
- **Neutral:** `bg`, `surface`, `border`, `text` and `muted`, all slightly cool.
- **Wash:** `wash-sun` top right, `wash-sea` bottom left, `wash-sky` bottom right, behind the cards only.

**The Two Modes Rule.** Every color has a light and a dark value, except the button and navigation fill, which is the same in both.

## Typography

The Mac's own typeface at every level. Hierarchy comes from size and weight.

- **Display** (600, 56px): the session timer only.
- **Lead** (700, 28px): today's first step.
- **Headline** (700, 26px): one page title per screen.
- **Figure** (600, 24px): totals and percentages in Progres.
- **Title** (600, 18px): card headings, usually with a 22px icon.
- **Large control** (600, 17px): the start button and the app name.
- **Body** (400, 15px): everything else; 500 for navigation, chips, pills and badges.
- **Label** (400, 13px): field labels, hints and secondary lines.

**The Steady Digits Rule.** Timers, durations, scores and totals use tabular figures.

## Layout

A fixed 212px sidebar sits beside a scrolling main area. Content is one centered column, at most 810px wide, with padding of 28px above, 32px at the sides and 48px below. Cards stack 18px apart. The background wash stays still while content scrolls.

The window's minimum is 760 x 560 and its default is 1000 x 760. The illustration hides when the first-step card's content is 560px wide or less.

## Elevation & Depth

Cards have a 1px border and a very faint shadow. The first-step card has a bluer border and a larger, soft shadow, so it leads the page. Its start button has a small blue shadow. Nothing else is raised.

## Shapes

Cards are 12px (14px for the first-step card), controls and badges 8px, bars 4px. The date and "Langkah pertama" labels are full pills.

## Components

- **Buttons:** primary uses the blue gradient; default is white with a border; quiet has neither until hovered. Hover changes take 150ms, or none with reduced motion. Focus is a 2px accent outline.
- **Category chips:** radio buttons in the category's color. The selected one has a 2px accent border.
- **Badges:** short facts at the end of a row, such as a duration or "Semua aman".
- **Navigation:** icon and label. The current page is filled blue with a light dot. A running session appears at the bottom on other pages.
- **Icons:** `src/Icon.svelte`, Lucide outlines with a 2px stroke. Add new ones there.
- **Illustration:** `src/FocusIllustration.svelte`, decorative and hidden from screen readers.
- **Inputs:** `bg` background, 1px border, 8px radius, label above.
- **Messages:** errors in a `danger-soft` box. Empty states are one sentence in `muted`.
- **Progress:** 10px tracks and 24px trend bars in `accent`, with the value written beside them.

## Do's and Don'ts

### Do:
- **Do** use the color properties in `src/styles.css` instead of literal values.
- **Do** give every new color a light and a dark value, with text contrast of at least 4.5:1.
- **Do** keep one main button per card.

### Don't:
- **Don't** use a category color for anything but that category.
- **Don't** add controls that do nothing.
- **Don't** use `danger` as an accent.
- **Don't** add a second typeface or another icon style.
