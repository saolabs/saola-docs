---
title: Components
description: Creating reusable .sao components with typed props, nested content, custom events and cross-platform CSS.
---

# Components

Components let you split complex views into focused, reusable `.sao` files that work identically in SSR, browser SPA hydration and native apps.

## Creating a component

Save components under `resources/saola/<context>/views/components/`. Declare all inputs with `@props` at the top of the file:

```sao
@props {
    title: string = '',
    subtitle: string = '',
    active: boolean = false
}

<template>
    <div @class({ 'card': true, 'card-active': active })>
        <h3 class="card-title">{{ title }}</h3>
        <p #if="subtitle" class="card-sub">{{ subtitle }}</p>
        <div class="card-body">
            @children
        </div>
    </div>
</template>
```

`@children` is where the content between the component's tags goes. A component has one `@children`.

## Using a component

Import it at the top of the caller view with `@use`, then invoke it as a PascalCase tag:

```sao
@use __component__ + 'card' as Card

<template>
    <Card title="Saola Kit" subtitle="Rust backend" :active="true">
        <p>Modular contexts and named routes.</p>
    </Card>
</template>
```

Use `:prop="expr"` for dynamic expressions (booleans, numbers, objects, variables) and `prop="literal"` for static strings.

### Several regions

A component can also name its regions. `@hasSlot('actions')` tells whether the caller filled one:

```sao
{{-- views/components/panel.sao --}}
<section class="panel">
    <div class="panel-body">@children</div>
    <footer #if="@hasSlot('actions')" class="panel-actions">@slot('actions')</footer>
</section>
```

```sao
<Panel>
    <p>Two files selected.</p>
    <button #slot="actions" type="button" @click(remove())>Delete</button>
</Panel>
```

Named slots in your own components work on the web, Tauri and Electron. In SwiftUI and Compose only the components of a UI library such as [saola-ui](saola-ui) take them; use `@children` or props in a view that also ships there.

## Emitting events to a parent

Inside a component, emit named events with `$view.emit('change', payload)` and listen from the parent with `@change(...)`:

```sao
{{-- Child component --}}
<button type="button" @click($view.emit('pick', item.id))>{{ item.label }}</button>
```

```sao
{{-- Parent view --}}
<FilterChip :item="tag" @pick(onPickTag($event)) />
```

This works on the web, iOS and macOS. Compose cannot listen to a component of your project yet: the Android build stops and names the view. For Android, keep the button in the parent view, or use a saola-ui component, whose events work everywhere.

## Writing native-safe component CSS

When targeting SwiftUI and Jetpack Compose alongside Web:

- Scope CSS classes to elements inside the same component — avoid descendant selectors crossing component boundaries (like `.parent .child-class`).
- Prefer `display: flex` and `grid-template-columns: repeat(N, minmax(0, 1fr))` over `position: absolute` or `flex-wrap`.
- Keep interactive states in state/props (`@class({ 'active': isOpen })`) rather than relying only on `:hover`.
