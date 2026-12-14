# UI contract

The design rules the window follows. Every rectangle is snapped to whole
device pixels, and nothing is positioned by measuring text.

## Tokens

Dark: ground `#0f0f10`, sidebar `#0b0b0c`, raised `#161617`, hover `#1d1d1f`,
line `#262628`, text `#f2f2f3`, muted `#9a9a9f`, success `#5fbf7f`,
warning `#e5a24a`, danger `#e5645a`, system segment `#4a4d53`, other apps
`#8f9299`.

Light: ground `#ffffff`, sidebar `#f6f6f7`, raised `#f2f2f3`, hover `#ebebed`,
line `#e3e3e6`, text `#111113`, muted `#5f5f66`, success `#2f8f55`,
warning `#b7791f`, danger `#c9372c`, system segment `#b4b7be`, other apps
`#7b8087`.

The theme follows the system. App data colors are a fixed 14-color palette per
theme; an app keeps its color by hashing its name. The focused app uses the
text color. No blue, no orange, no accent color anywhere.

## Type

One sans family (Inter from the system when present), mono for number columns.
Body 15, secondary 14 muted, small 13, page title 15, group headers 14 muted,
big total 40 weight 600, buttons 13. Nothing below 13. Text scale 80 to 150
percent (Ctrl plus, Ctrl minus, Ctrl 0; saved in `~/.config/trim/ui.toml`).

## Shell

- Window minimum 900 by 600. The layout holds down to 600 wide: columns drop by
  priority, never overlap, never clip without an ellipsis.
- Sidebar 240 (200 under 1100 window width), 1px right border, 16 padding.
  Top: app icon 24px next to "Trim" 15px in the text color. Search button 36px
  with a 1px border, then the nav (Overview, Apps, Timeline, Crash reports,
  Health) as 36px items. Selected item: hover background, text color, weight
  500. Bottom: Settings button 36px, above it "Trim uses" 13 muted over the PSS
  value 15 with a per-process tooltip.
- Header bar 48px, 1px bottom border, the page title once, left edge equal to
  the content's left edge.
- Content padding 32 (24 under 1100), 24 top.

## Tables

One column engine returns the visible columns and their rectangles; the header
and every row call it with the same width. Gutter 16. Name column never below
160. Actions area reserved 220 at the right, always, so buttons appearing on
hover move nothing.

- Overview row 48: marker 22, name, state 200 left, memory 96 right, cpu 64
  right. Priority to hide: CPU, State.
- Apps row 44: marker 22, name, behavior 168 (control 144 by 32), typical 96
  right, peak 96 right, standby 104 right, last wake 112 left.
- Header 32, group header 32.

Cells are clipped to their rectangle; text that does not fit ends in an
ellipsis. Numbers are right aligned with units, and the header is aligned the
same way as its column. No wrapping inside a row.

## Rows and buttons

- Marker: the app's real desktop icon at 16px, otherwise a rounded badge in
  the app color with a short monogram (JS, Py, sd, PW).
- Hover changes only the row background and the visibility of buttons inside
  the reserved actions area. A test asserts no other rectangle moves.
- Row buttons: 28 high, 12 padding, 1px border in the line color, 13px text,
  transparent fill, hover background, sentence case, pointing hand cursor.
- Buttons by state: background app: Limit, Freeze, Close, More. Capped:
  Remove cap, Freeze, Close, More. Frozen: Wake, Close, More. Focused or
  protected: More only. A button that cannot work is not drawn.
- More opens a menu (no layout shift): Show processes, Force quit now,
  Copy details.

## Pages

- Overview: total line, properties row, memory bar 32px with labeled segments,
  marks row ("n GiB available"), plan block, grouped app list with one Other
  apps row at the end of Background.
- Apps: filter input (36 high, 1px border, raised background, placeholder
  "Filter apps"), the Apps columns, Behavior control, Learning for Typical and
  Peak until enough samples.
- Timeline: stall strip, stacked memory chart with a shared x axis and y
  labels, crosshair tooltip, action markers, range chips, legend.
- Crash reports: cause rows and the last-minute chart with top processes.
- Health: one 64px row per check with an OK / Needs attention / Unavailable
  tag, the fix hint and Copy fix.
- Command menu (Ctrl K): filter input and real commands (go to page, pause,
  resume, settings).
- Settings: text size.

## Motion

Only answers an action: 500 ms bar resize, 180 ms panels, 100 ms hover, all off
under reduced motion.
