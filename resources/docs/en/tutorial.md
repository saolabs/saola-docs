---
title: Step-by-step tutorial
description: From an empty project to a server-rendered notes page that calls the API by route name, running locally.
---

# Step-by-step tutorial

You will build a notes page: the server renders the list and a form adds items without a reload. Install the tools first as in [Installation](installation).

## 1. Create the project

```bash
laravel new notes-app --rust
cd notes-app
```

```bash
cargo add saola-kit --features page,tokens
```

Register the provider in `src/app.rs`, right after `Application::configure()`:

```rust
.with_providers(|providers| {
    providers.add(saola_kit::SaolaServiceProvider::new());
})
```

## 2. Scaffold the app

```bash
saola install
```

`saola install` creates `src/saola.rs`, the contexts, starter screens, the HTML shell `resources/views/_system/app.html` and the browser entry `resources/js/web.ts`, which Vite bundles.

## 3. Write the module

Create `src/modules/mod.rs` containing `pub mod notes;`, add `mod modules;` to `src/lib.rs`, then create `src/modules/notes.rs`. Data stays in memory to keep this short; a real app uses a model and a migration.

```rust
use std::sync::Mutex;

use laravel::http::{Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

// Demo storage: gone on restart. Use a model and a migration in a real app.
static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[laravel::input]
pub struct NewNote {
    title: String,
}

pub struct Notes;

impl SaolaModule for Notes {
    fn name(&self) -> &'static str {
        "notes"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            ctx.get("/notes", page).name("notes.index").page("web.modules.notes.index");
            ctx.post("/notes", store).name("notes.store");
        }
    }
}

async fn page(request: Request) -> laravel::Result<Response> {
    let notes = NOTES.lock().unwrap().clone();
    Ok(SaolaPage::new("web", "web.modules.notes.index", json!({ "notes": notes }))
        .title("Notes")
        .respond(&request)
        .await)
}

async fn store(request: Request) -> laravel::Result<Json<Vec<String>>> {
    let input: NewNote = request.json()?;
    let mut notes = NOTES.lock().unwrap();
    notes.push(input.title);
    Ok(Json(notes.clone()))
}
```

Register the module in `src/saola.rs`, after `.with_module(Home)`:

```rust
.with_module(crate::modules::notes::Notes)
```

## 4. Write the view

Create `resources/saola/web/views/modules/notes/index.sao`:

```sao
@props { notes: string[] = [] }
@state items: string[] = notes
@state title: string = ''

<script setup lang="ts">
    async function add(): Promise<void> {
        const res = await App.Http.post(App.Router.href('web.notes.store'), { title })
        if (res.status) {
            setItems(res.data)
            setTitle('')
        }
    }
</script>

<template>
    <div class="screen">
        <h1 class="title">Notes</h1>
        <form @submit.prevent(add())>
            <input type="text" @bind(title)>
            <button type="submit" class="btn">Add</button>
        </form>
        <ul>
            <li #foreach="items as item">{{ item }}</li>
        </ul>
        <a href="{{ href('web.home') }}">Home</a>
    </div>
</template>
```

- The route is `.name("notes.store")` and the view calls `web.notes.store`: the context is added to the name. The view never writes a path.
- `@props` receives what the server sends; `@state` holds the changeable copy.
- `res.status` is `true` on success; an HTTP error status is thrown as an `Error`.
- `@bind(title)` binds the input both ways.

## 5. Configure, build, run

```bash
saola config:init --preset default --name Notes --id com.example.notes
```

```bash
saola add web
```

```bash
saola build web
```

The skeleton keeps sessions and cache in Postgres. The normal way is to set `DATABASE_URL` in `.env` and run `cargo run -- migrate`. Just to try this tutorial you need no database:

```bash
SESSION_DRIVER=cookie CACHE_STORE=memory cargo run -- serve --host 127.0.0.1 --port 8000
```

While you keep editing, `npm run dev` starts the server and recompiles the views and assets on every save.

Open `http://127.0.0.1:8000/notes`, add a few items and reload: the list arrives rendered by the server.
