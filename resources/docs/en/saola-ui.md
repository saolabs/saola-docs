---
title: Saola UI
description: Cross-platform component library with one JSON spec and four implementations: Web, SwiftUI, Jetpack Compose and Rust desktop.
---

# Saola UI

`saola-ui` is the official cross-platform component library for Saola (`@use saolaui::...`). Every component is defined by a single JSON specification and implemented identically across four targets:

- **Web**: `.sao` + CSS (`resources/sao/`)
- **Apple (iOS & macOS)**: SwiftUI (`SaolaUI`)
- **Android**: Jetpack Compose (`dev.saola.ui`)
- **Linux & Windows**: Rust desktop (`saola-ui` `desktop` feature on `saola-native`)

## When is `saola-ui` optional vs. needed?

- **Web only (SSR + SPA) or Tauri / Electron**: `saola-ui` is **optional**. You can write `.sao` views using plain HTML/CSS, Tailwind CSS, or any web styling library. Add `saola-ui` only if you want its 77 adaptive components or plan to share views with True Native later.
- **True Native apps (SwiftUI, Jetpack Compose, Rust desktop)**: **`saola-ui` is used** so `.sao` views map cleanly to native OS widgets across all platforms.

## Setup in a project

Add `saola-ui` to your `Cargo.toml` (or run `cargo add saola-ui`):

```toml
[dependencies]
saola-ui = "0.2"
```

`saola-kit` discovers any Cargo dependency carrying `[package.metadata.saola] ui = "saolaui"` automatically during `saola:build`, registers it in `storage/saola/ui-libraries.json`, and wires its CSS, Swift package and Android Gradle module.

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
- **Width < 900px**: `Scaffold` renders `topBar` + `bottomBar`, and turns `sidebar` into a slide-over drawer.
- **`surface="neutral"`**: Keeps page backgrounds pure white/neutral gray while applying your `seed` color to primary buttons, active tabs and focus rings.

## Language picker pattern

Always render the language switcher as a `Menu` dropdown with `caret="true"` and `MenuItem`:

```sao
<Menu :label="seo.language" caret="true">
    <MenuItem #foreach="seo.alternates as alt" #key="alt.locale" :label="alt.name" :href="alt.url" :selected="alt.current" />
</Menu>
```

## Component groups

| Category | Components |
|---|---|
| Foundation | `Theme`, `Surface`, `Text`, `Strong`, `Em`, `Icon`, `Image`, `Divider`, `Spacer`, `Box` |
| Layout | `Scaffold`, `ScrollView`, `Row`, `Stack`, `Grid`, `SectionHeader` |
| Navigation | `TopAppBar`, `NavBar`, `NavRail`, `NavItem`, `Shortcut`, `Breadcrumbs`, `Breadcrumb`, `Tabs`, `TabItem`, `Pagination`, `Link` |
| Actions & Inputs | `Button`, `IconButton`, `Fab`, `TextField`, `SearchField`, `Select`, `Checkbox`, `Radio`, `Switch`, `Slider`, `DatePicker`, `Composer` |
| Overlays & Feedback | `Menu`, `MenuItem`, `Modal`, `Alert`, `Toast`, `Badge`, `Spinner`, `ProgressBar`, `Skeleton`, `Banner`, `EmptyState`, `Stat` |

Props, events and slots of all 77 components are listed in `resources/COMPONENTS.md` inside `saola-ui` (generated from the specs).
