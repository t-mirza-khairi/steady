---
name: Pelacak Belajar
description: A quiet, flat desktop study tracker with one accent and system type
colors:
  aksen: "#1f4e8c"
  aksen-gelap: "#7fb0ee"
  aksen-tipis: "#e3ecf8"
  aksen-tipis-gelap: "#22324a"
  di-aksen: "#ffffff"
  di-aksen-gelap: "#0d1a2b"
  latar: "#f5f5f5"
  latar-gelap: "#181818"
  kartu: "#ffffff"
  kartu-gelap: "#222222"
  garis: "#dddddd"
  garis-gelap: "#393939"
  teks: "#1f1f1f"
  teks-gelap: "#ebebeb"
  redup: "#5f5f5f"
  redup-gelap: "#a9a9a9"
  bahaya: "#a8321f"
  bahaya-gelap: "#ff9b87"
  bahaya-tipis: "#fbeae6"
  bahaya-tipis-gelap: "#41241e"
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
    fontSize: "20px"
    fontWeight: 600
    lineHeight: 1.5
  title:
    fontFamily: "-apple-system, system-ui, sans-serif"
    fontSize: "17px"
    fontWeight: 700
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
spacing:
  label: "4px"
  list: "8px"
  row: "10px"
  form: "14px"
  stack: "16px"
  card: "20px"
components:
  button-primary:
    backgroundColor: "{colors.aksen}"
    textColor: "{colors.di-aksen}"
    rounded: "{rounded.control}"
    padding: "7px 14px"
  button-primary-large:
    backgroundColor: "{colors.aksen}"
    textColor: "{colors.di-aksen}"
    rounded: "{rounded.control}"
    padding: "14px"
  button-default:
    backgroundColor: "{colors.kartu}"
    textColor: "{colors.teks}"
    rounded: "{rounded.control}"
    padding: "7px 14px"
  button-quiet:
    textColor: "{colors.redup}"
    rounded: "{rounded.control}"
    padding: "7px 14px"
  nav-item-active:
    backgroundColor: "{colors.aksen-tipis}"
    textColor: "{colors.teks}"
    rounded: "{rounded.control}"
    padding: "7px 14px"
  chip:
    textColor: "{colors.teks}"
    rounded: "{rounded.control}"
    padding: "6px 12px"
  chip-selected:
    backgroundColor: "{colors.aksen-tipis}"
    textColor: "{colors.teks}"
    rounded: "{rounded.control}"
    padding: "6px 12px"
  card:
    backgroundColor: "{colors.kartu}"
    rounded: "{rounded.card}"
    padding: "20px"
  input:
    backgroundColor: "{colors.latar}"
    textColor: "{colors.teks}"
    rounded: "{rounded.control}"
    padding: "7px 10px"
  alert:
    backgroundColor: "{colors.bahaya-tipis}"
    textColor: "{colors.bahaya}"
    rounded: "{rounded.control}"
    padding: "10px 14px"
---

# Design System: Pelacak Belajar

## Overview

**Creative North Star: "The Quiet Study Desk"**

A cleared desk in the evening: only what the session needs is in view. Plain cards sit on a slightly darker page in one column, set in the system typeface. Size and weight carry the hierarchy, and the loudest elements are the main button and the running timer.

There are no illustrations, icons, gradients, shadows or animations in the interface today. It follows the system's light or dark setting, with the same layout and color roles in both.

The accent is deep blue, chosen by the owner on 26 December 2026 to replace an earlier green. The surfaces around it are true neutral grays, so blue is the only cool color on screen.

**Key Characteristics:**
- One deep blue accent over true neutral grays
- System type, with seven sizes from 13px to 56px
- Flat, bordered cards in a single column
- Fixed sidebar with text-only navigation
- Light and dark modes with matching roles

## Colors

True neutral surfaces with one deep blue accent and one warning red. Frontmatter names match the CSS custom properties in `src/gaya.css`; the `-gelap` entries are the dark values of the same property, set with `light-dark()`.

### Primary
- **Desk Blue** (`aksen`, #1f4e8c light / #7fb0ee dark): main buttons, selected category borders, focus outlines, checkboxes and radios, progress and trend bars, hovered button borders, and the running-session border in the sidebar.
- **Blue Wash** (`aksen-tipis`, #e3ecf8 / #22324a): background of the current page and selected category.
- **On-Accent** (`di-aksen`, #ffffff / #0d1a2b): text on main buttons.

### Tertiary
- **Brick Warning** (`bahaya`, #a8321f / #ff9b87): deadlines due today or overdue, "Perlu diulang", and error text.
- **Brick Wash** (`bahaya-tipis`, #fbeae6 / #41241e): background of error messages.

### Neutral
- **Desk Surface** (`latar`, #f5f5f5 / #181818): page background and the inside of input fields.
- **Paper** (`kartu`, #ffffff / #222222): cards and default buttons.
- **Pencil Rule** (`garis`, #dddddd / #393939): borders, table rules, the sidebar divider and empty progress tracks.
- **Ink** (`teks`, #1f1f1f / #ebebeb): main text and the target line in the trend chart.
- **Faded Ink** (`redup`, #5f5f5f / #a9a9a9): dates, labels, units, completed assignments and quiet buttons.

The neutrals have no tint: red, green and blue are equal in every value.

### Named Rules
**The No Green Rule.** Green is not used anywhere in the interface or the app icon. Blue is the accent.

**The Two Modes Rule.** Every color has a light and a dark value.

## Typography

**Display Font:** -apple-system (with system-ui, sans-serif)
**Body Font:** -apple-system (with system-ui, sans-serif)

**Character:** The Mac's own typeface at every level, so the app reads as a native tool. Hierarchy comes from size and weight, not a second family.

### Hierarchy
- **Display** (600, 56px, 1.15): the running session timer only.
- **Headline** (700, 26px, 1.25, -0.01em): one page title per screen, with balanced wrapping.
- **Figure** (600, 24px, 1.5): totals and percentages in Progres. Attached units drop to 15px regular in Faded Ink.
- **Lead** (600, 20px, 1.5): the first step for today.
- **Title** (700, 17px, 1.5): card headings. The large start button uses this size at weight 600.
- **Body** (400, 15px, 1.5): everything else. Assignment names are bold.
- **Label** (400, 13px, 1.5): field labels, hints, dates under charts and secondary table lines. Table headers use weight 500.

### Named Rules
**The Steady Digits Rule.** Timers, durations, scores and totals use tabular figures, so numbers do not shift as they change.

## Layout

A fixed 180px sidebar sits beside a scrolling main area. Main content is one centered column, at most 780px wide, with padding of 28px above, 32px at the sides and 48px below. The sidebar is padded 20px by 12px, with 4px between items.

Cards and the content inside them stack 16px apart. Inline groups use a 10px gap and wrap. Labels sit 4px above fields, lists use 8px, and form grids use 14px. These values are written directly in the CSS; there are no spacing properties.

Forms use two equal columns for paired fields and three for scores. Summary figures use three columns, and the weekly trend uses eight. There are no breakpoints: the window's minimum size of 760 x 560 keeps this layout usable, and the default is 1000 x 760.

## Elevation & Depth

The system is flat for now. It uses no shadows: cards stand out through a 1px Pencil Rule border and a lighter surface than the page. Inputs reverse this, using the page color inside a card so they look slightly recessed.

This describes the current state, not a ban. Shadows may be added later if a new layer, such as a dialog, needs one.

## Shapes

Gently rounded rectangles in three sizes: cards (12px), controls and messages (8px), and data bars (4px). Trend bars round only their top corners. Borders are 1px throughout; the trend chart's target line is 2px.

There are no pills or circles apart from native radio buttons.

## Components

Changes are immediate: the app has no transitions or animations.

### Buttons
Plain and compact, with weight showing importance.
- **Shape:** gently rounded (8px), 1px border, 7px by 14px padding.
- **Primary:** accent background, On-Accent text, weight 600. The start button fills its card's width, with 14px padding and 17px text.
- **Default:** Paper background, Pencil Rule border, Ink text.
- **Quiet:** no background or visible border, Faded Ink text. Used for navigation, "Ubah", "Semua tugas" and "Buang sesi".
- **Hover:** the border takes the accent. This has no visible effect on primary buttons, whose border is already the accent.
- **Focus:** 2px accent outline, offset 2px.
- **Disabled:** 50% opacity and the default cursor.

### Chips
Category choices are radio buttons presented as chips.
- **Style:** 1px Pencil Rule border, 8px radius, 6px by 12px padding.
- **Selected:** accent border with accent wash background.
- **Focus:** the same outline as buttons.

### Cards / Containers
- **Corner Style:** 12px.
- **Background:** Paper on Desk Surface.
- **Shadow Strategy:** none; see Elevation & Depth.
- **Border:** 1px Pencil Rule.
- **Internal Padding:** 20px.

### Inputs / Fields
- **Style:** full width, Desk Surface background, 1px Pencil Rule border, 8px radius, 7px by 10px padding, with a 13px Faded Ink label above.
- **Choices:** native 17px checkboxes and radios in the accent color.
- **Focus:** the same outline as buttons.
- **Error:** shown as a message, not on the field itself.

### Navigation
Text-only quiet buttons, left-aligned in the sidebar. The current page has the accent wash, Ink text and weight 600. While a session runs, other pages show its category and time in an accent-bordered button at the bottom of the sidebar.

### Tables and Lists
Rows are separated by 1px rules, with no zebra striping or vertical lines. The last row has no rule. Secondary details sit under the main line at 13px. Completed assignments fade to Faded Ink.

### Messages
Errors appear in a Brick Wash box with Brick Warning text, 8px radius and 10px by 14px padding. Empty states are one sentence in Faded Ink.

### Session Timer
The running time is the largest text in the app, with its category above it in Faded Ink and one primary button, "Selesai", below.

### Progress Bars and Trend
Category progress is a 10px track in Pencil Rule with an accent fill, and the value written beside it. The weekly trend uses 24px accent bars in a 140px plot, with an Ink line for each week's target and the hours written above.

## Do's and Don'ts

### Do:
- **Do** use the color properties in `src/gaya.css` instead of literal values, so each color is defined in one place.
- **Do** give every new color a light and a dark value.
- **Do** use tabular figures for times, scores and totals.
- **Do** write the value beside a bar, as Progres does.
- **Do** reuse the three existing radii: 12px cards, 8px controls, 4px bars.

### Don't:
- **Don't** use green, including for success or completion.
- **Don't** tint the grays; keep them neutral.
- **Don't** use Brick Warning as the accent; it already means overdue, needs repeating or failed.
- **Don't** add a second typeface to create hierarchy; use the existing sizes and weights.
