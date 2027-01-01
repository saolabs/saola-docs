---
title: UI Component Catalog & Custom Libraries
description: Every saola-ui component by group, the layout props they share, and how to package a component library of your own.
---

# UI Component Catalog & Custom Libraries

`saola-ui` has **80 components**. Each one has a single JSON spec and three implementations your views can use: Web (`.sao`), iOS/macOS (`SaolaUI` in Swift) and Android (`dev.saola.ui` in Compose). The **Saola UI** section of this site shows them live, with every prop, event and slot.

## Importing components

Import multiple root-exported components together or reference a group explicitly:

```sao
@use saolaui::{ Theme, Scaffold, TopAppBar, NavBar, NavItem, Button, Card }
@use saolaui::inputs::TextField
@use saolaui::overlays::{ Menu, MenuItem, Modal }
```

## All 80 components

| Category | Count | Components |
|---|---|---|
| Foundation | 9 | `Theme`, `Surface`, `Text`, `Strong`, `Em`, `Icon`, `Image`, `Avatar`, `WebView` |
| Layout | 14 | `Scaffold`, `ScrollView`, `Box`, `Row`, `Stack`, `Grid`, `Card`, `ListGroup`, `Accordion`, `Carousel`, `Divider`, `Spacer`, `Hero`, `Footer` |
| Actions | 5 | `Button`, `IconButton`, `Fab`, `Chip`, `Link` |
| Inputs | 11 | `TextField`, `SearchField`, `Checkbox`, `Radio`, `Switch`, `Slider`, `Select`, `SelectOption`, `Segment`, `SegmentItem`, `DatePicker` |
| Navigation | 10 | `TopAppBar`, `NavBar`, `NavRail`, `NavItem`, `Shortcut`, `Breadcrumbs`, `Breadcrumb`, `Tabs`, `TabItem`, `Pagination` |
| Data | 15 | `ListItem`, `SectionHeader`, `Badge`, `Cover`, `Rating`, `ReorderList`, `ReorderItem`, `SwipeItem`, `SwipeAction`, `Stat`, `MediaCard`, `MiniPlayer`, `Table`, `TableRow`, `TableCell` |
| Feedback | 6 | `Spinner`, `ProgressBar`, `ProgressRing`, `Skeleton`, `Banner`, `EmptyState` |
| Overlays | 6 | `Menu`, `MenuItem`, `Modal`, `Alert`, `Toast`, `Loading` |
| Chat | 4 | `Message`, `Composer`, `CodeBlock`, `TypingIndicator` |

## Shared layout props

Every component except `Theme`, `Strong` and `Em` also takes layout props, so a screen needs little CSS of its own:

| Props | Use |
|---|---|
| `margin`, `marginX`, `marginY`, `marginTop`, `marginBottom`, `marginStart`, `marginEnd` | Space around the component |
| `width`, `height`, `minWidth`, `maxWidth`, `minHeight`, `maxHeight` | Size |
| `fill`, `grow`, `shrink`, `alignSelf`, `span`, `order` | Its place in a `Row`, `Stack` or `Grid` |
| `anchor`, `offset`, `hidden` | Pinned to an edge, moved, or not shown |

```sao
<Row gap="md" padding="sm">
    <TextField label="Title" :value="title" @input(setTitle($event)) fill="true" />
    <Button @click(save())>Save</Button>
</Row>
```

Spacing takes a step of one scale: `none` (0), `xs` (4), `sm` (8), `md` (16), `lg` (24), `xl` (32), or a number of pixels such as `gap="12"`. `fill="true"` takes the space that is left.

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
