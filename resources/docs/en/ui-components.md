---
title: UI Component Catalog & Custom Libraries
description: Complete 77-component reference for saola-ui across Web, SwiftUI, Jetpack Compose, and Rust Desktop, plus custom library packaging.
---

# UI Component Catalog & Custom Libraries

`saola-ui` defines **77 components** from single JSON specs and compiles/implements each one across four targets: Web (`.sao`), iOS/macOS (`SaolaUI` Swift), Android (`dev.saola.ui` Compose), and Desktop Rust (`saola-ui::desktop`).

## Importing components

Import multiple root-exported components together or reference a group explicitly:

```sao
@use saolaui::{ Theme, Scaffold, TopAppBar, NavBar, NavItem, Button, Card }
@use saolaui::inputs::TextField
@use saolaui::overlays::{ Menu, MenuItem, Modal }
```

## Complete 77-component catalog

| Category | Count | Components |
|---|---|---|
| Foundation | 8 | `Theme`, `Surface`, `Text`, `Strong`, `Em`, `Icon`, `Image`, `Avatar` |
| Layout | 13 | `Scaffold`, `ScrollView`, `Box`, `Row`, `Stack`, `Grid`, `Card`, `Accordion`, `Carousel`, `Divider`, `Spacer`, `Hero`, `Footer` |
| Actions | 5 | `Button`, `IconButton`, `Fab`, `Chip`, `Link` |
| Inputs | 11 | `TextField`, `SearchField`, `Checkbox`, `Radio`, `Switch`, `Slider`, `Select`, `SelectOption`, `Segment`, `SegmentItem`, `DatePicker` |
| Navigation | 10 | `TopAppBar`, `NavBar`, `NavRail`, `NavItem`, `Shortcut`, `Breadcrumbs`, `Breadcrumb`, `Tabs`, `TabItem`, `Pagination` |
| Data | 15 | `ListItem`, `SectionHeader`, `Badge`, `Cover`, `Rating`, `ReorderList`, `ReorderItem`, `SwipeItem`, `SwipeAction`, `Stat`, `MediaCard`, `MiniPlayer`, `Table`, `TableRow`, `TableCell` |
| Feedback | 5 | `Spinner`, `ProgressBar`, `Skeleton`, `Banner`, `EmptyState` |
| Overlays | 6 | `Menu`, `MenuItem`, `Modal`, `Alert`, `Toast`, `Loading` |
| Chat | 4 | `Message`, `Composer`, `CodeBlock`, `TypingIndicator` |

## Shared layout props (`SUILayoutProps`)

Components declaring `"layoutProps": true` accept unified cross-platform layout attributes cleanly without custom CSS wrappers:

```sao
<Row gap="md" pad="sm">
    <TextField label="Title" :value="title" @input(setTitle($event)) fill="true" />
    <Button @click(save())>Save</Button>
</Row>
```

Common spacing tokens map cleanly (`xs` → `4`, `sm` → `8`, `md` → `16`, `lg` → `24`) alongside `fill="true"` (`flex: 1` / `.frame(maxWidth: .infinity)` / `Modifier.weight(1f)`).

## Building or renaming a custom UI library

Any Rust crate can act as a portable `.sao` component library by adding `[package.metadata.saola]` in `Cargo.toml`:

```toml
[package.metadata.saola]
ui = "acme"
resources = "resources"
```

1. `saola-kit` scans Cargo metadata into `storage/saola/ui-libraries.json` (`SAOLA_UI_LIBS`), wiring Web, Swift sources, Kotlin modules, and bundled fonts automatically.
2. Rename a library alias in your project's `sao.config.json`:

   ```json
   {
     "ui": {
       "kit": "saola-ui"
     }
   }
   ```

   This lets templates write `@use kit::actions::Button` instead of `saolaui`.

### Next steps

Review visual consistency rules in [Design Rules](design-rules) or native extension details in [Native Bridges & CSS](native-bridges).
