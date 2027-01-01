---
title: Saola UI
description: Cross-platform component library. One JSON spec per component, drawn by the web, SwiftUI and Jetpack Compose.
---

# Saola UI

`saola-ui` is the official cross-platform component library for Saola (`@use saolaui::...`). Every component has one JSON specification and is drawn by each platform's own toolkit:

- **Web**: `.sao` + CSS (`sao/`)
- **Apple (iOS & macOS)**: SwiftUI (`SaolaUI`)
- **Android**: Jetpack Compose (`dev.saola.ui`)
- **Linux & Windows**: Rust widgets are in the crate (`desktop` feature), but `.sao` views cannot use them yet. Ship there with Tauri: see [Desktop](desktop)

## When is `saola-ui` optional vs. needed?

- **Web only (SSR + SPA) or Tauri / Electron**: `saola-ui` is **optional**. You can write `.sao` views using plain HTML/CSS, Tailwind CSS, or any web styling library. Add `saola-ui` only if you want its adaptive components or plan to share views with True Native later.
- **True Native apps (SwiftUI, Jetpack Compose)**: **`saola-ui` is used** so `.sao` views map cleanly to native OS widgets across all platforms.

## Setup in a project

Add `saola-ui` to your `Cargo.toml` (or run `cargo add saola-ui`):

```toml
[dependencies]
saola-ui = "0.4"
```

`saola-kit` discovers any Cargo dependency carrying `[package.metadata.saola] ui = "saolaui"` automatically during `saola build`, registers it in `storage/saola/ui-libraries.json`, and wires its CSS, Swift package and Android Gradle module.

## Adaptive shell (`Theme` and `Scaffold`)

Use one `Scaffold` layout per context across web and mobile:

```sao
@use saolaui::{ Theme, Scaffold, TopAppBar, NavBar, NavItem, ScrollView, Menu, MenuItem, IconButton }

@state drawerOpen: boolean = false

<template>
    <Theme seed="#e5482a" mode="system" surface="neutral">
        <Scaffold drawerOnly="true" :drawerOpen="drawerOpen" @drawerClose(setDrawerOpen(false))>
            <ScrollView #slot="sidebar" fill="true">
                @useBlock('drawer')
            </ScrollView>
            <header #slot="header" class="topbar">...</header>
            <TopAppBar #slot="topBar" title="My App">
                <IconButton #slot="leading" icon="menu" label="Menu" @click(setDrawerOpen(true)) />
            </TopAppBar>
            <NavBar #slot="bottomBar">
                <NavItem icon="home" label="Home" :active="true" to="home" />
            </NavBar>
            <ScrollView fill="true">
                @useBlock('content')
            </ScrollView>
        </Scaffold>
    </Theme>
</template>
```

- **Width >= 900px**: `Scaffold` renders `header` (or `rail` for workspace apps) and hides `topBar`/`bottomBar`.
- **Width < 900px**: `Scaffold` renders `topBar` + `bottomBar`, and turns `sidebar` into a slide-over drawer (`bottomBar` automatically hides while `drawerOpen` is true).
- **`surface="neutral"` and `colors` prop**: Keeps page backgrounds pure white/neutral gray while applying your `seed` color to primary buttons, active tabs and focus rings. Since `saola-ui` 0.3.16, pass `colors` (`surface`, `sidebar`, `rail`, plus `dark`) to customize region surfaces per project.
- **Native Liquid Glass on iOS 26+**: With `saola-ui` 0.4+ and `saola-native` 0.4.16+, `NavBar` + `NavItem` bridge directly into `SaolaRoot`'s native `UITabBarController` for genuine iOS Liquid Glass droplet refraction, scrubbing, and transitions; `IconButton`, `Fab`, and `Button` also provide `variant="glass"` backed by native `.glassEffect(...)`.

## Language picker pattern

Always render the language switcher as a `Menu` dropdown with `caret="true"` and `MenuItem` (on web `Menu` scrolls automatically when taller than the viewport, and `Escape` closes it while returning focus to the trigger):

```sao
<Menu :label="seo.language" caret="true">
    <MenuItem #foreach="seo.alternates as alt" #key="alt.locale" :label="alt.name" :href="alt.url" :selected="alt.current" />
</Menu>
```

## Find a component

- [UI Components](ui-components) lists every component by group.
- The **Saola UI** section of this site shows each one live, with its props, events and slots.
- `COMPONENTS.md` inside the `saola-ui` crate has the same tables for your editor or AI agent.
