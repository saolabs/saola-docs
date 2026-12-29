---
title: Working with AI coding agents
description: Install the Saola guides and skills with saola agents, then set up Claude Code, Codex, Cursor and other agents to follow the project conventions.
---

# Working with AI coding agents

`saola-kit` ships architecture guides and **skills** (packaged workflows) for coding agents. Install them into your project once and the agent writes `.sao`, routes and configuration the Saola way instead of guessing from Laravel PHP or React.

## Install the guides

With `saola-kit` added and `SaolaServiceProvider` registered (see [Installation](installation)), run this in the directory that holds `Cargo.toml`:

```bash
saola agents
```

It does three things:

| Creates | Content |
|---|---|
| `.agents/saola/*.md` | Agent-neutral guides: architecture, contexts and presentation, URLs and authentication, planning, multi-platform configuration, project layout, scripts, saola-ui, native apps, delivery |
| `.claude/skills/saola-*/SKILL.md` | Claude Code skills, each pointing at one of those guides |
| One line in `AGENTS.md` | Tells agents to read `.agents/saola/README.md` (the file is created if missing) |

Commit all three so newcomers and their agents share them. Rerunning with unchanged files does nothing. After upgrading `saola-kit`, if a guide differs from the bundled one the command stops with `differs. Move it aside and rerun`: rename your copy, rerun, then compare. Keep project decisions in your own documents rather than editing `.agents/saola/`.

## Laravel for Rust skills

A project created with `laravel new <name> --rust` already has `.agents/skills/` (database and models, validation, auth, queues, testing, upgrading...), `AGENTS.md` and `CLAUDE.md`. Those cover the framework; the `saola-*` skills add the Saola part.

## Per-agent setup

### Claude Code

Skills live in `.claude/skills/`, so they are picked up automatically. Type `/saola-plan` to call one, or just describe the task and the agent chooses by each skill's `description`. The skeleton's `CLAUDE.md` contains only `@AGENTS.md`; in an older project without it, add it:

```bash
echo '@AGENTS.md' > CLAUDE.md
```

### Codex

Codex reads `AGENTS.md`, so it reaches `.agents/saola/`. Its project skills live in `.agents/skills/`, while `saola agents` writes to `.claude/skills/`. To call `$saola-plan`, copy them:

```bash
mkdir -p .agents/skills && cp -R .claude/skills/saola-* .agents/skills/
```

### Cursor

Cursor reads `AGENTS.md` and, for compatibility, `.claude/skills/`. In Agent chat type `/` and search for the skill name. If your version does not list it, copy the skills into `.agents/skills/` as for Codex.

### Other agents

Any agent that can read repository files works. If it does not read `AGENTS.md`, start with:

```text
Read AGENTS.md and .agents/saola/README.md, and follow them before writing code.
```

How tools discover skills changes between versions; when yours differs from this page, follow that tool's documentation.

## Giving an agent good tasks

- Name the context and platform: "add an orders page to the `admin` context, web only".
- Ask it to check its own work: `saola check`, `cargo test`, `saola build web`, `saola config:show`.
- Forbid edits to generated output: `platforms/*/generated/`, `public/build/`, `resources/js/saola/`, `resources/views/<context>/`.
- For UI, ask it to look props up in saola-ui's `COMPONENTS.md` instead of guessing.

## Without an agent

Everything a skill does is an ordinary CLI command. Follow the [Step-by-step tutorial](tutorial) and the [CLI Reference](cli-reference).
