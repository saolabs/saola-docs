---
title: Directives
description: Conditional rendering, loops, two-way bindings, dynamic classes, events and slots in .sao templates.
---

# Directives

Saola templates support both attribute directives (`#if`, `#foreach`, `@bind`, `@click`) and block directives (`@if ... @endif`, `@foreach ... @endforeach`) that compile across MiniJinja, browser DOM and native SwiftUI/Compose.

## Conditional rendering

### Attribute form (`#if`, `#elseif`, `#else`)

```sao
<p #if="error" class="alert">{{ error }}</p>
<p #elseif="loading" class="muted">Loading...</p>
<p #else>Ready</p>
```

### Block form (`@if`, `@elseif`, `@else`, `@endif`)

```sao
@if(drawer)
    <IconButton icon="menu" :label="trans('web.docs.contents')" @click(setDrawerOpen(true)) />
@else
    <a class="brand" href="{{ href(__site.rp + 'home') }}">Saola</a>
@endif
```

## Loops (`#foreach` and `@foreach`)

Always supply a stable `#key` on iterated elements so browser hydration and SwiftUI/Compose diffing track items accurately:

```sao
<ul>
    <li #foreach="items as item" #key="item.id">
        {{ item.name }}
    </li>
</ul>
```

You can also use the `@foreach(items as item)` block form when wrapping multiple sibling nodes.

## Bindings and dynamic attributes

| Syntax | Meaning | Example |
|---|---|---|
| `:attr="expr"` | Bind a dynamic prop or HTML attribute | `:label="seo.language"` |
| `@bind(state)` | Two-way input/textarea binding | `<input @bind(title)>` |
| `@class({ ... })` | Conditional CSS classes | `@class({ 'nav-link': true, 'nav-on': active })` |
| `@disabled(cond)` | Conditional disabled state | `<button @disabled(busy)>Save</button>` |
| `{{ expr }}` | Escaped text interpolation | `<h1>{{ page.title }}</h1>` |

> **Native tip**: Never build class names by string concatenation like `class="tab-{{ name }}"` when CSS selectors must match them. Use `@class({ 'tab-a': name === 'a' })` instead.

## Events

```sao
<form @submit.prevent(save())>
    <input value="{{ name }}" @input(setName(value(event)))>
    <button type="button" @click(reset())>Reset</button>
</form>
```

Supported event modifiers across web and native include `@click`, `@submit.prevent`, `@input`, and `@change`.

## Named slots (`#slot`)

Pass content into named slots of layout or UI library components:

```sao
<Scaffold>
    <header #slot="header">...</header>
    <NavBar #slot="bottomBar">...</NavBar>
    <main>Default content slot</main>
</Scaffold>
```

### Next steps

Learn how to compose reusable components in [Components](components).
