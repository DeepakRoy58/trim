# UI contract

Source of truth for the Trim UI. Copied from the build brief sections 8 and 9.

## 8. UI specification

### 8.1 Tokens
Dark theme: ground #0f0f10, sidebar #0b0b0c, raised #161617, hover #1d1d1f, line #262628, text #f2f2f3, muted #9a9a9f. Primary button fill #f2f2f3 with label #0f0f10. Success #5fbf7f, warning #e5a24a, danger #e5645a. System segment #5a5d63, other-apps segment #8f9299.
Light theme: ground #ffffff, sidebar #f6f6f7, raised #f2f2f3, hover #ebebed, line #e3e3e6, text #111113, muted #5f5f66. Primary button fill #111113 with label #ffffff. Success #2f8f55, warning #b7791f, danger #c9372c. System segment #a9acb3, other-apps segment #7b7e86.
App data colors (nine, in order): #e59c4a, #d9788b, #7cc49a, #c3cf6a, #d6b68d, #e5815a, #a8a560, #c4675a, #e5b86a. Hash app id, pick next unused color. Focused app uses text color token.

### 8.2 Type scale
Font: Inter, tabular figures, weights 400 and 500 (600 only for big total). Body 15px/22px. Secondary 14px/20px muted. Small 13px/18px. Page title 15px weight 500. Group headers 14px weight 500 muted. Big total 40px/44px weight 600. Buttons 14px weight 500, 36px tall, 14px horizontal padding, 6px radius. Sidebar items 15px, 36px tall. List rows 48px tall. Header bar 48px tall. Nothing below 13px.

### 8.3 Shell
Sidebar 240px. Logo mark 20px plus "Trim" 15px weight 500. Search button 36px tall. Nav items: Overview, Profiles, Crash reports, Setup. "Your profiles" group below nav only when profiles exist. Sidebar footer empty unless attention needed.

### 8.4 Memory bar
Height 32px. Full width. Radius 6px. 2px gaps. Segments: focused (text color), apps above 1.2% (data colors), Other apps, System, free (hatched). Width = memory/total as flex-basis %. Animate 500ms ease-out. Every segment at least 3px. role="img" with aria-label. Each segment has data-seg and data-bytes.

### 8.5 Overview
Total line: used at 40px weight 600 + " of {total} GiB in use" at 15px muted. Properties row: Free, Memory pressure, Swap, CPU, Temperature. Memory bar. Forecast callout when memory low. App list grouped by state.

### 8.6 Profiles, Crash reports, Setup, Command menu, Tray
See brief section 8.5-8.9.

## 9. Verification contract
See brief section 9 for the 12 automated tests.