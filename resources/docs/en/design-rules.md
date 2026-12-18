---
title: UI Design Rules
description: Mandatory cross-platform UI rules for Saola: dropdown language picker, single adaptive Scaffold layout, and neutral surfaces.
---

# UI Design Rules

Every Saola interface — Web (SSR + SPA), iOS, Android, macOS, and desktop — follows three mandatory design rules so one `.sao` codebase stays consistent across every screen width and platform.

## 1. Language picker: always a dropdown menu

1. **Never list languages inline** as `EN | VI`, `English · Tiếng Việt`, tabs, chips, or country flags — even when only two languages exist.
2. **Use a single `Menu` trigger with `caret="true"`** showing the **autonym** of the active language (`English`, `Tiếng Việt`).
3. **Each `MenuItem` displays the target language's autonym** (`English`, `Tiếng Việt`, `日本語`), links to the translation of the **current page**, and marks the active item with `:selected="alt.current"`.
4. **Full reload on language switch**: `MenuItem` with `:href` automatically renders `<a data-nav="false">` on web so `__site` and translations reload cleanly, and triggers `SaolaRouter.restart()` on native.

```sao
@use saolaui::{ Menu, MenuItem }

<Menu :label="seo.language" caret="true">
    <MenuItem #foreach="seo.alternates as alt" #key="alt.locale" :label="alt.name" :href="alt.url" :selected="alt.current" />
</Menu>
```

## 2. One adaptive layout per context (`Scaffold`)

- **Never split `site.native.sao` for layout differences**. One context uses one `site.sao` powered by `saolaui::Scaffold`.
- **Switch chrome by viewport width (`900px`)**, not by platform:
  - **Width >= 900px**: `Scaffold` displays `#slot="header"` (for websites/docs) or `#slot="rail"` (for workspace apps).
  - **Width < 900px**: `Scaffold` displays `#slot="topBar"` and `#slot="bottomBar"` (`NavBar`), and turns `#slot="sidebar"` into a slide-out drawer opened by `IconButton icon="menu"`.
- **Secondary navigation on narrow screens**: Place docs navigation or filters in `@block('drawer')` and pass `drawerOnly="true"` to `Scaffold` when desktop renders that list inline inside the page body.

## 3. Neutral surfaces with brand accent only

Keep backgrounds crisp white or neutral gray (`<Theme seed="#d93a11" mode="system" surface="neutral">`). Reserve the brand color for primary buttons, active navigation indicators, and focus outlines.

## 4. Fix missing capabilities in `saola-ui`

If a layout or interactive widget lacks a prop across Web, SwiftUI, or Compose, add it to the `saola-ui` spec and all four targets rather than patching around it in project CSS or `.native.sao` files.

### Next steps

Learn how named routes and `App.Router` work in [Router](router).
