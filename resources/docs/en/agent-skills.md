---
title: Saola skills
description: saola-plan, saola-name, saola-config, saola-urls-and-auth, saola-script, saola-ui and saola-native — when to use each, how to call it and what you get.
---

# Saola skills

A skill is a short `SKILL.md`: its `description` tells the agent when to use it, its body points at the full guide in `.agents/saola/`. Install them with `saola agents` (see [Working with AI coding agents](ai-agents)).

| Skill | Use it when | You get |
|---|---|---|
| `saola-plan` | Starting, extending or redesigning an app | An approved `docs/DESIGN_<slug>_<date>.md` and the libraries to install |
| `saola-name` | There is no name yet, or you doubt it | 3–5 names checked against registries and domains; slug and bundle id |
| `saola-config` | Adding a context, platform or app (user, admin) | A `sao.config.json` scaffolded by CLI and verified with `saola config:show` |
| `saola-urls-and-auth` | Writing links, forms, API calls, routes or login | Code that only uses `href()`, named routes, the right cookie/Bearer mode |
| `saola-script` | Writing the script of a view or a shared `.ts` module, or fixing `saola check` errors | Typed code that compiles for every platform |
| `saola-ui` | Building or changing a screen | The correct saola-ui components and props |
| `saola-native` | Editing views/scripts/CSS that ship to iOS, Android or native desktop; signing and release | No edits under `generated/`, unchanged web behaviour |

> `saola-kit` 0.9 installs all seven. Older versions install fewer: upgrade, then run `saola agents` again.

## `saola-plan`: from idea to design

```text
/saola-plan I want a booking app for a small clinic: a website for patients and an app for reception.
```

The agent reads the project, interviews you in rounds (name and users, platforms, data, main flows, sign-in, quality), reads it back for confirmation, then writes the design document. It **writes no code and installs nothing before you approve**. When a decision changes, the document changes first.

## `saola-name`: pick a name

```text
/saola-name A task notes app for sales teams; the name must be easy to say in Vietnamese.
```

The agent proposes several families of names, checks them with real commands (`cargo search`, `npm view`, `dig`, `gh`) and gives a shortlist with a recommendation. You choose. Trademark clearance stays your job.

## `saola-config`: multi-platform configuration

```text
/saola-config Add a separate admin app, desktop on Tauri.
```

The agent uses `saola config:init`, `saola context:add`, `saola app:add`, `saola app:target` and confirms with `saola config:show`. Details in [sao.config.json](configuration).

## `saola-urls-and-auth`: routes and authentication

```text
/saola-urls-and-auth Review the views in resources/saola/web and fix hard-coded paths.
```

The rules are in [URLs & Routes](url-and-routes) and [Authentication](auth).

## `saola-script`, `saola-ui` and `saola-native`

```text
Use the saola-script skill: run saola check and fix every error in resources/saola/app.
```

```text
Use the saola-ui skill: build an orders list with search, pagination and an empty state.
```

```text
Use the saola-native skill: build main:android, group the compiler warnings and fix the largest group.
```

## Write a skill for your project

Create `.claude/skills/<name>/SKILL.md` (Codex: `.agents/skills/<name>/SKILL.md`):

```text
---
name: release-checklist
description: Use before releasing this app to production.
---

1. Run cargo test.
2. Run saola build web.
3. Follow docs/RELEASE.md.
```

The `description` decides whether the agent calls the skill on its own, so describe the situation precisely.
