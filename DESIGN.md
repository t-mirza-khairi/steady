---
name: Steady
description: A desktop study tracker in lime, leaf green and deep teal, with pointed tags and a night-to-lake study panel
colors:
  bg: "#ffffff"
  bg-dark: "#0c1b1f"
  tint: "#f3f8f9"
  tint-dark: "#142a2f"
  border: "#e3ebed"
  border-dark: "#284148"
  field-border: "#82979b"
  field-border-dark: "#67858c"
  text: "#0d3438"
  text-dark: "#e6f1f0"
  muted: "#566f73"
  muted-dark: "#9fb6b8"
  accent: "#01575c"
  accent-dark: "#86d9b4"
  danger: "#b42318"
  danger-dark: "#ff9b87"
  danger-soft: "#fdece9"
  danger-soft-dark: "#41241e"
  track: "#e9eff0"
  track-dark: "#243c42"
  lime: "#e3f296"
  leaf: "#5bb989"
  teal: "#01575c"
  teal-dark: "#0d7276"
  mint: "#bfe6d2"
  pale: "#dcebf2"
  ink: "#04383c"
  white: "#ffffff"
  night: "#054463"
  dusk: "#176a7a"
typography:
  display:
    fontFamily: "'Kumbh Sans', system-ui, sans-serif"
    fontSize: "34px"
    fontWeight: 500
    lineHeight: 1.15
  headline:
    fontFamily: "'Kumbh Sans', system-ui, sans-serif"
    fontSize: "30px"
    fontWeight: 500
    lineHeight: 1.2
    letterSpacing: "-0.01em"
  figure:
    fontFamily: "'Kumbh Sans', system-ui, sans-serif"
    fontSize: "26px"
    fontWeight: 500
    lineHeight: 1.5
  title:
    fontFamily: "'Kumbh Sans', system-ui, sans-serif"
    fontSize: "20px"
    fontWeight: 500
    lineHeight: 1.3
  step:
    fontFamily: "'Kumbh Sans', system-ui, sans-serif"
    fontSize: "17px"
    fontWeight: 500
    lineHeight: 1.35
  body:
    fontFamily: "'Kumbh Sans', system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "'Kumbh Sans', system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.5
  chart:
    fontFamily: "'Kumbh Sans', system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 500
    lineHeight: 1.5
rounded:
  track: "3px"
  block: "7px"
  field: "10px"
  hours: "14px"
  panel: "16px"
  pill: "999px"
spacing:
  label: "4px"
  row: "10px"
  days: "12px"
  form: "14px"
  stack: "16px"
  lists: "22px"
  page: "36px"
  page-today: "28px"
components:
  button-primary:
    backgroundColor: "{colors.teal}"
    textColor: "{colors.lime}"
    rounded: "{rounded.pill}"
    padding: "7px 18px"
  button-primary-hover:
    backgroundColor: "#013f45"
    textColor: "{colors.lime}"
  button-panel:
    backgroundColor: "{colors.white}"
    textColor: "{colors.teal}"
    rounded: "{rounded.pill}"
    padding: "9px 26px"
  button-panel-hover:
    backgroundColor: "{colors.lime}"
    textColor: "{colors.teal}"
  button-default:
    textColor: "{colors.text}"
    rounded: "{rounded.pill}"
    padding: "7px 18px"
  button-quiet:
    textColor: "{colors.muted}"
    rounded: "{rounded.pill}"
    padding: "7px 18px"
  day-past:
    backgroundColor: "{colors.lime}"
    textColor: "{colors.ink}"
    rounded: "{rounded.panel}"
    padding: "10px 16px 10px 10px"
  day-today:
    backgroundColor: "{colors.teal}"
    textColor: "{colors.white}"
    rounded: "{rounded.panel}"
    padding: "10px 16px 10px 10px"
  day-next:
    backgroundColor: "{colors.leaf}"
    textColor: "{colors.ink}"
    rounded: "{rounded.panel}"
    padding: "10px 16px 10px 10px"
  form-panel:
    backgroundColor: "{colors.tint}"
    rounded: "{rounded.panel}"
    padding: "22px 24px"
  input:
    backgroundColor: "{colors.bg}"
    textColor: "{colors.text}"
    rounded: "{rounded.field}"
    padding: "7px 12px"
  alert:
    backgroundColor: "{colors.danger-soft}"
    textColor: "{colors.danger}"
    rounded: "{rounded.field}"
    padding: "10px 14px"
---

# Design System: Steady

## Overview

**Creative North Star: "The Lakeside Evening"**

A plain white work area beside a tall study panel, where a starry night sky runs down to a city on a lake. Color comes in solid blocks of lime, leaf green and deep teal. Dates, hours and scheduled blocks are tags with one pointed end.

The owner supplied a reference picture for this look on 26 December 2026. It replaces the blue "Bright Study Desk" design. The picture's search, bell, profile and settings were left out at the owner's request, because the app has no such functions. The app was renamed from Pelacak Belajar to Steady the same day.

**Key Characteristics:**
- Content sits directly on the page, not in cards
- Solid lime, leaf and teal blocks carry the color
- Tags with one pointed end for dates, hours and blocks
- One illustrated panel holds the next step and the timer
- Light and dark modes; the panel and the color blocks stay the same in both

## Colors

Frontmatter names match the CSS custom properties in `src/styles.css`. Entries ending in `-dark` are the dark values of the same property, set with `light-dark()`. Entries without a dark pair are the same in both modes.

### Primary
- **Teal** (`teal`): main buttons, today's day bar, navigation tooltips and Rust blocks. Text on it is `lime` or `white`.
- **Accent** (`accent`): icons, the current page, focus outlines and progress. It is teal in light mode and light green in dark mode.

### Secondary
- **Lime** (`lime`): past days, Matematika, text on main buttons, and hover on the panel's button.
- **Leaf** (`leaf`): coming days, Laporan, trend bars and the circle behind a finished item.

### Tertiary
- **Mint** (`mint`): Video blocks.
- **Pale** (`pale`): Teori lain blocks.
- **Night, Dusk** (`night`, `dusk`): the study panel's gradient only. Panel text stays on these two; the lighter horizon belongs to the landscape.

### Neutral
- **Page and surfaces** (`bg`, `tint`): the page, and the form panels and hovers on it.
- **Lines** (`border`, `field-border`, `track`): dividers, control outlines, and empty progress. Schedule blocks without a category also use `track`.
- **Text** (`text`, `muted`): main and secondary text. `ink` is the text on light color blocks.
- **Status** (`danger`, `danger-soft`): due today, overdue, "Perlu diulang", errors, and the consequences and confirm buttons of actions that cannot be undone.

**Fixed meanings:** in the week chart, Matematika is lime, Laporan leaf, Teori lain pale, Rust teal and Video mint. In the day bars, past is lime, today teal and next leaf. The two sets are separate, so labels always say which is meant.

**The Ink Rule.** Text on lime, leaf, mint and pale is `ink` in both modes. White on leaf fails contrast.

## Typography

**Font:** Kumbh Sans (with system-ui), a variable font bundled in `src/fonts/` so the app works offline.

**Character:** One round, geometric typeface at every level. Headings are medium weight (500), not bold; size does most of the work.

### Hierarchy
- **Display** (500, 34px): the day name or running timer in the panel.
- **Headline** (500, 30px): one page title per screen.
- **Figure** (500, 26px): totals and percentages in Progres.
- **Title** (500, 20px): section headings; 18px for Statistik.
- **Step** (500, 17px): the first step or current category in the panel.
- **Body** (400, 15px): everything else; 600 for key values and assignment names.
- **Label** (400, 13px): field labels, hints, table headings and secondary lines.
- **Chart** (500, 12px): the week chart's block names. Its axis uses the same size at 400.

**The Steady Digits Rule.** Timers, durations, scores and totals use tabular figures.

## Layout

Three columns fill the window: a 72px icon rail, a scrolling main area, and a 272px study panel. The panel is on every page. Main content is at most 900px wide, with padding of 28px above, 36px at the sides and 40px below. Sections are 36px apart (28px on Hari ini) and items within them 16px.

Hari ini has two rows: day bars beside a 190px statistics column, then the week chart beside today's lists. Urgent assignments sit between the rows, and only when there are none does their section move into the lists. The second row becomes one column when the content is 640px wide or less, the first at 560px. Week chart blocks show an icon when their name does not fit.

At 940px or less, the panel becomes a band above the content, with the landscape at its right end, and shows only on Hari ini. The bottom of the rail shows the running timer on every page, or a start button for the panel's category when no session runs. At 640px high or less, the rail's gaps shrink so it still fits. The default window is 1160 x 800 and the minimum is 760 x 560.

## Elevation & Depth

Flat. Areas are separated by color, space and 1px lines.

### Shadow Vocabulary
- **Panel button** (`box-shadow: 0 6px 16px rgb(2 40 60 / 28%)`): the white main button on the gradient.
- **Page button** (`box-shadow: 0 8px 18px rgb(1 87 92 / 20%)`): "Lihat semua tugas" on Hari ini when no assignment is urgent.

**The Two Shadows Rule.** Only these two buttons are raised.

## Shapes

- **Pointed tags:** the right end is a 10px point, cut with `--pointed`; the left corners are rounded (10px on dates and hours, 7px on chart blocks).
- **Pills:** buttons, the category picker and percentages.
- **Blocks:** day bars and form panels are 16px, the study hours box 14px, fields and messages 10px.
- **Circles:** 40px marks beside list items, and the statistics ring.

## Components

### Buttons
- **Primary:** teal pill with lime text; darker teal on hover.
- **Panel:** white pill with teal text; lime on hover.
- **Default:** outlined pill; `tint` fill and accent outline on hover.
- **Quiet:** no outline and `muted` text; `tint` fill on hover. In the panel it is white.
- **Confirm:** default pill with `danger` text, naming what is lost, after a quiet "Batal". Saving something that cannot be changed later starts from a primary button instead of a quiet one, and names the empty fields. In the panel it is filled with `bg` and sits on its own line.
- **States:** changes take 150ms, or none with reduced motion. Focus is a 2px accent outline, lime in the panel. Disabled is 50% opacity.

### Navigation
22px icons in the rail, `muted` until hovered or current. The current page is `accent` with a 3px marker on the rail's edge. The page name appears in a teal tooltip on hover and focus. In a narrow window, the timer or a round 40px start button sits at the bottom, both outlined in `accent`. The start button's tooltip names the category it starts.

### Day Bars
Three bars, normally yesterday, today and tomorrow. Each has a pointed white date tag, the plan and two values. Past and current days add a wavy progress line and a percentage. The line's shape is fixed; only its filled length is data.

### Week Chart
One row per day. Hours count from the start of each day's session, so evenings and Sunday morning share a scale. Blocks are pointed tags in the category's color. Blocks under 45 minutes show an icon instead of a name, with the full text in the tooltip and accessible label. A dot marks the current time. Gaps between blocks stay empty.

"Ubah jadwal" opens a `tint` panel below the chart: the date, a choice between only that date and every such weekday with a line that says what changes, then the day's activities with "Ubah" and "Hapus". The add and edit form replaces the list, and its button names the day it saves to.

### Line Charts
`src/LineChart.svelte`, one value over time: a 2px `accent` line with 8px dots, `border` grid lines and the latest value written at its end. Dates are spaced by the calendar, and the axis need not start at zero. Hovering shows a teal tooltip, and the same values are in a table on the page.

### Statistics
A three-part ring around a rocket, with the same three values as labeled 5px bars below. The ring is decorative.

### Study Panel
From top to bottom: emblem, first step, category picker, start button, study hours, day name or timer, landscape. With an urgent assignment picked on Hari ini, its step and name show here and "Kembali ke rencana" sits under the start button. During a session, the current category, the assignment's name if it started from one, and "Selesai belajar" replace the picker and start button; the step stays. After saving, the saved minutes show under the controls until the next session starts, also on Gym, with what is left of the day card's target if there is one. On Gym without a running session, it shows the next exercise, program picker, "Catat set" and training days instead.

### Desktop Widget
`src-tauri/widget/SteadyWidget.swift`: the study panel's night-to-dusk gradient, white text, `#d5eaee` secondary text and a lime progress bar with its value written below. It uses the system font, because the bundled Kumbh Sans is only a web font.

### Lists and Tables
List items have a 40px circle with an icon, a name with a `muted` line below, and a value at the end. A finished item's circle is leaf with a check. A dashed circle with a plus marks an empty place that can be filled. Clickable rows get a rounded `tint` background on hover. A check always means reached; criteria use plain dots. Tables have 1px row lines and no outer border.

### Day Toggles
Seven round buttons of up to 30px, Monday to Sunday, below an app's name in Bahasa Inggris. The app's own logo (`src/logos/`) replaces the circle mark. A used day is leaf with a check, today has a 2px accent outline, and later days are disabled.

### Assistant
The owner's messages are `mint` bubbles on the right; answers are text on the page, about 65 characters wide, with paragraphs, bold text and lists nested one level. A new message shows from its start, unless the owner is reading further up.

"Percakapan lama" opens a `tint` panel above the chat with the saved chats, newest first: the first message on one line, its date below in `muted`, and "Hapus" at the end. The list scrolls inside the panel. Opening a chat closes it.

An empty chat shows up to four suggested questions as outlined buttons above the message field. They have 20px corners, because long ones wrap onto two lines. Each button's text is exactly what it sends.

A change that needs approval is a `tint` panel with the action as a question, its consequence in `danger` when it cannot be undone, its values with one line per array item, "Izinkan" and "Tolak". Afterwards it says "Kamu izinkan", "Kamu tolak" or "Dibatalkan".

The message field sits on the window's bottom edge, with the current status above it. Its rounded box grows with the text and has 20px corners and a `tint` fill. Below the text it holds a plus button for files, the model picker (maker's mark and name) and a `muted` effort picker on the left, and a round arrow button, "Kirim", on the right. Attached files are listed above the field, each with "Hapus", and at the top of the sent bubble. A small `muted` line under the list says what is left out of Word and PowerPoint files. A square icon, "Berhenti", replaces "Kirim" while the assistant answers. The disabled "Kirim" is `muted` on `track` instead of faded, so it stays readable. A small line in the sent bubble says when the assistant restarted without the content of its files, which must be attached again.

### Inputs / Fields
`bg` fill, 1px `field-border`, 10px corners, 13px label above. macOS shows today's date or a sample time in an empty date or time field, so its label says "(belum diisi)" until it is complete, and a refused save shows a message. Add and edit forms sit in a `tint` panel.

### Messages
Errors use a `danger-soft` box. Empty states are one sentence in `muted`.

### Icons and Illustrations
- **Icons:** `src/Icon.svelte`, Lucide outlines with a 1.6px stroke. Add new ones there.
- **Illustrations:** flat inline SVG. The landscape is `src/Scene.svelte`. All are hidden from screen readers except the logo.

## Do's and Don'ts

### Do:
- **Do** use the color properties in `src/styles.css` for interface colors. Literal colors are for illustrations.
- **Do** check new colors in both modes, with text contrast of at least 4.5:1.
- **Do** write the value beside every bar, because lime and leaf bars are faint on white.
- **Do** show at most one teal main button on a page at a time.
- **Do** draw images as inline SVG or bundle them as files. The app's CSP blocks `data:` URLs in CSS.

### Don't:
- **Don't** put white text on lime, leaf, mint or pale.
- **Don't** change a category's color in the week chart.
- **Don't** wrap sections in cards.
- **Don't** add controls that do nothing.
- **Don't** use `danger` as an accent.
- **Don't** add a second typeface or another icon style.
