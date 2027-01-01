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

### Several values (`@switch`)

```sao
@switch(status)
    @case('open')
        <p>Open</p>
        @break
    @default
        <p>Closed</p>
@endswitch
```

Coming from Blade: there is no `@isset`, `@unless` or `@forelse`, write them with `@if`.

## Loops (`#foreach` and `@foreach`)

Always supply a stable `#key` on iterated elements so browser hydration and SwiftUI/Compose diffing track items accurately:

```sao
<ul>
    <li #foreach="items as item" #key="item.id">
        {{ item.name }}
    </li>
</ul>
```

Use an id or a slug as the key. A key with spaces, such as a title, leaves the list empty when the browser takes over a server-rendered page.

You can also use the `@foreach(items as item)` block form when wrapping multiple sibling nodes.

A `foreach` gives no index. To number the rows, count with `@for`:

```sao
<ol>
    @for(i = 0; i < items.length; i++)
        <li>{{ i + 1 }}. {{ items[i].name }}</li>
    @endfor
</ol>
```

## Bindings and dynamic attributes

| Syntax | Meaning | Example |
|---|---|---|
| `:attr="expr"` | Bind a dynamic prop or HTML attribute; `false` leaves the attribute out | `:label="seo.language"` |
| `@bind(state)` | Two-way input/textarea binding | `<input @bind(title)>` |
| `@class({ ... })` | Conditional CSS classes | `@class({ 'nav-link': true, 'nav-on': active })` |
| `@disabled(cond)` | Conditional disabled state | `<button @disabled(busy)>Save</button>` |
| `@checked(cond)` | Conditional checked state | `<input type="checkbox" @checked(done) @change(setDone(!done))>` |
| `{{ expr }}` | Escaped text interpolation | `<h1>{{ page.title }}</h1>` |
| `{!! html !!}` | HTML printed as it is, only for content you trust. SwiftUI and Compose show the tags as text | `<div>{!! page.body !!}</div>` |

> **Native tip**: Never build class names by string concatenation like `class="tab-{{ name }}"` when CSS selectors must match them. Use `@class({ 'tab-a': name === 'a' })` instead.

## Events

```sao
<form @submit.prevent(save())>
    <input value="{{ name }}" @input(setName(event.target.value))>
    <button type="button" @click(reset())>Reset</button>
</form>
```

Supported event modifiers across web and native include `@click`, `@submit.prevent`, `@input`, and `@change`.

In a plain element, `event` is the browser event, so the text is `event.target.value`. A [saola-ui](saola-ui) component hands you the value itself as `$event`.

### `<select>`

Write both halves of the binding:

```sao
<select value="{{ color }}" @change(setColor(event.target.value))>
    <option value="red" :selected="color === 'red'">Red</option>
    <option value="blue" :selected="color === 'blue'">Blue</option>
</select>
```

The web reads `selected` on the options; iOS and macOS read `value` on the `<select>`. `@bind` on a `<select>` shows an empty picker on iOS and macOS up to `saola-compiler` 0.0.28.

## Parts for one platform

`@only('ios', 'android') … @endonly` and `<ios> … </ios>` keep a piece of the template for the platforms you name. See [Native Bridges](native-bridges).

## Named slots (`#slot`)

Pass content into the named slots of a UI library component:

```sao
<Scaffold>
    <header #slot="header">...</header>
    <NavBar #slot="bottomBar">...</NavBar>
    <main>Default content slot</main>
</Scaffold>
```
