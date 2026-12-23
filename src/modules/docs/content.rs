//! Docs live in `resources/docs/<locale>/<slug>.md` (front matter `title`, `description`); the order is `resources/docs/nav.json`.
//! A page missing in a language falls back to the default language.
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::modules::LOCALES;

const ROOT: &str = "resources/docs";

#[derive(Deserialize)]
pub struct Section {
    pub section: String,
    pub pages: Vec<String>,
}

#[derive(Serialize)]
pub struct Heading {
    pub id: String,
    pub text: String,
    pub level: u8,
}

#[derive(Serialize)]
pub struct Page {
    pub slug: String,
    pub title: String,
    pub description: String,
    /// Blocks, not HTML: the same view renders them on the web and in SwiftUI / Compose, which cannot draw raw HTML.
    pub blocks: Vec<Value>,
    pub toc: Vec<Heading>,
    /// Shown in the default language because this one has no translation yet.
    pub fallback: bool,
}

pub fn nav() -> Vec<Section> {
    std::fs::read_to_string(format!("{ROOT}/nav.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn slugs() -> Vec<String> {
    nav().into_iter().flat_map(|s| s.pages).collect()
}

// ponytail: reads and renders the file on every request; cache by mtime if docs traffic ever matters.
pub fn load(locale: &str, slug: &str) -> Option<Page> {
    load_from(ROOT, locale, slug)
}

fn load_from(root: &str, locale: &str, slug: &str) -> Option<Page> {
    if !slugs().iter().any(|s| s == slug) {
        return None;
    }
    let (source, fallback) = match std::fs::read_to_string(format!("{root}/{locale}/{slug}.md")) {
        Ok(s) => (s, false),
        Err(_) => (
            std::fs::read_to_string(format!("{root}/{}/{slug}.md", LOCALES[0].code)).ok()?,
            true,
        ),
    };
    let (meta, body) = front_matter(&source);
    let (blocks, toc) = render(body);
    Some(Page {
        slug: slug.to_owned(),
        title: meta("title").unwrap_or_else(|| slug.to_owned()),
        description: meta("description").unwrap_or_default(),
        blocks,
        toc,
        fallback,
    })
}

/// Title of a page for the sidebar, without rendering it.
pub fn title(locale: &str, slug: &str) -> String {
    let read = |l: &str| std::fs::read_to_string(format!("{ROOT}/{l}/{slug}.md")).ok();
    read(locale)
        .or_else(|| read(LOCALES[0].code))
        .and_then(|s| front_matter(&s).0("title"))
        .unwrap_or_else(|| slug.to_owned())
}

#[derive(Clone, Serialize)]
pub struct SearchEntry {
    pub slug: String,
    pub title: String,
    pub section: String,
    pub description: String,
    pub haystack: String,
}

pub(crate) fn fold_search(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let mapped =
            match ch {
                'á' | 'à' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ' | 'ầ' | 'ẩ' | 'ẫ' | 'ậ'
                | 'Á' | 'À' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ắ' | 'Ằ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â' | 'Ấ' | 'Ầ' | 'Ẩ' | 'Ẫ'
                | 'Ậ' => 'a',
                'đ' | 'Đ' => 'd',
                'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' | 'É' | 'È' | 'Ẻ' | 'Ẽ' | 'Ẹ' | 'Ê'
                | 'Ế' | 'Ề' | 'Ể' | 'Ễ' | 'Ệ' => 'e',
                'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' | 'Í' | 'Ì' | 'Ỉ' | 'Ĩ' | 'Ị' => 'i',
                'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ' | 'ờ' | 'ở' | 'ỡ' | 'ợ'
                | 'Ó' | 'Ò' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ố' | 'Ồ' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ' | 'Ớ' | 'Ờ' | 'Ở' | 'Ỡ'
                | 'Ợ' => 'o',
                'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' | 'Ú' | 'Ù' | 'Ủ' | 'Ũ' | 'Ụ' | 'Ư'
                | 'Ứ' | 'Ừ' | 'Ử' | 'Ữ' | 'Ự' => 'u',
                'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' | 'Ý' | 'Ỳ' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'y',
                other => {
                    for lc in other.to_lowercase() {
                        out.push(lc);
                    }
                    continue;
                }
            };
        out.push(mapped);
    }
    out
}

pub fn search_index(locale: &str) -> Vec<SearchEntry> {
    let mut entries = Vec::new();
    for sec in nav() {
        for slug in sec.pages {
            let source = std::fs::read_to_string(format!("{ROOT}/{locale}/{slug}.md"))
                .or_else(|_| std::fs::read_to_string(format!("{ROOT}/{}/{slug}.md", LOCALES[0].code)))
                .unwrap_or_default();
            let (meta, body) = front_matter(&source);
            let title = meta("title").unwrap_or_else(|| slug.clone());
            let description = meta("description").unwrap_or_default();
            let headings: Vec<&str> = body
                .lines()
                .filter_map(|line| {
                    let t = line.trim_start();
                    t.strip_prefix("### ").or_else(|| t.strip_prefix("## "))
                })
                .collect();
            let raw = format!("{title} {description} {} {slug} {}", sec.section, headings.join(" "));
            let haystack = format!("{} {}", raw.to_lowercase(), fold_search(&raw));
            entries.push(SearchEntry {
                slug,
                title,
                section: sec.section.clone(),
                description,
                haystack,
            });
        }
    }
    entries
}

fn front_matter(source: &str) -> (impl Fn(&str) -> Option<String> + '_, &str) {
    let (head, body) = source
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .unwrap_or(("", source));
    let get = move |key: &str| {
        head.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
            .map(|v| v.trim().to_owned())
    };
    (get, body)
}

/// Markdown → blocks `{t: h|p|ul|ol|code|quote|table|hr}`; inline text is spans `{k: t|b|i|c|a, x, slug?, url?}`.
/// h2/h3 get an `id` and form the table of contents. The `# h1` is dropped: the view prints the title.
// ponytail: nested lists are flattened into their outer list; add depth when docs need it.
fn render(markdown: &str) -> (Vec<Value>, Vec<Heading>) {
    let mut blocks = Vec::new();
    let mut toc = Vec::new();
    let mut spans: Vec<Value> = Vec::new();
    let (mut strong, mut em, mut link): (bool, bool, Option<Value>) = (false, false, None);
    let mut list: Option<(bool, Vec<Value>)> = None;
    let mut list_depth = 0;
    let mut code: Option<(String, String)> = None;
    let mut image: Option<(String, String)> = None;
    let mut table: Option<(Vec<Value>, Vec<Value>, Vec<Value>)> = None; // head, rows, current row
    let mut in_quote = false;
    let mut seen_h1 = false;

    for event in Parser::new_ext(markdown, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH) {
        match event {
            Event::Start(Tag::Strong) => strong = true,
            Event::End(TagEnd::Strong) => strong = false,
            Event::Start(Tag::Emphasis) => em = true,
            Event::End(TagEnd::Emphasis) => em = false,
            Event::Start(Tag::Link { dest_url, .. }) => link = Some(target(&dest_url)),
            Event::End(TagEnd::Link) => link = None,
            Event::Start(Tag::Image { dest_url, .. }) => image = Some((dest_url.to_string(), String::new())),
            Event::End(TagEnd::Image) => {
                if let Some((src, alt)) = image.take() {
                    if !spans.is_empty() {
                        blocks.push(
                            json!({ "t": if in_quote { "quote" } else { "p" }, "spans": std::mem::take(&mut spans) }),
                        );
                    }
                    blocks.push(json!({ "t": "img", "src": src, "alt": alt }));
                }
            }
            Event::Start(Tag::List(start)) => {
                list_depth += 1;
                let (_, items) = list.get_or_insert((start.is_some(), Vec::new()));
                if !spans.is_empty() {
                    items.push(json!(std::mem::take(&mut spans)));
                }
            }
            Event::End(TagEnd::List(_)) => {
                list_depth -= 1;
                if list_depth == 0
                    && let Some((ordered, items)) = list.take()
                {
                    blocks.push(json!({ "t": if ordered { "ol" } else { "ul" }, "items": items }));
                }
            }
            Event::End(TagEnd::Item) if !spans.is_empty() => {
                if let Some((_, items)) = list.as_mut() {
                    items.push(json!(std::mem::take(&mut spans)));
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(l) => l.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                code = Some((lang, String::new()));
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((lang, text)) = code.take() {
                    let trimmed = text.trim_end();
                    let lines = highlight_lines(&lang, trimmed);
                    blocks.push(json!({ "t": "code", "lang": lang, "text": trimmed, "lines": lines }));
                }
            }
            Event::Text(text) if code.is_some() => code.as_mut().unwrap().1.push_str(&text),
            Event::Text(text) if image.is_some() => image.as_mut().unwrap().1.push_str(&text),
            Event::Text(text) => push_span(&mut spans, &text, false, strong, em, link.as_ref()),
            Event::Code(text) => push_span(&mut spans, &text, true, strong, em, link.as_ref()),
            Event::SoftBreak | Event::HardBreak => push_span(&mut spans, " ", false, false, false, link.as_ref()),
            Event::End(TagEnd::Paragraph) if list.is_none() && table.is_none() => {
                if !spans.is_empty() {
                    blocks.push(
                        json!({ "t": if in_quote { "quote" } else { "p" }, "spans": std::mem::take(&mut spans) }),
                    );
                }
            }
            Event::End(TagEnd::Paragraph) if list.is_some() => push_span(&mut spans, " ", false, false, false, None),
            Event::Start(Tag::BlockQuote(_)) => in_quote = true,
            Event::End(TagEnd::BlockQuote(_)) => in_quote = false,
            Event::End(TagEnd::Heading(level)) => {
                let text: String = spans
                    .drain(..)
                    .filter_map(|s| s["x"].as_str().map(str::to_owned))
                    .collect();
                if level == HeadingLevel::H1 && !seen_h1 {
                    seen_h1 = true;
                    continue;
                }
                let level = if level <= HeadingLevel::H2 { 2 } else { 3 };
                let id = slugify(&text);
                toc.push(Heading {
                    id: id.clone(),
                    text: text.clone(),
                    level,
                });
                blocks.push(json!({ "t": "h", "level": level, "id": id, "text": text }));
            }
            Event::Start(Tag::Table(_)) => table = Some((Vec::new(), Vec::new(), Vec::new())),
            Event::End(TagEnd::TableCell) => {
                if let Some((_, _, row)) = table.as_mut() {
                    row.push(json!(std::mem::take(&mut spans)));
                }
            }
            Event::End(TagEnd::TableHead) => {
                if let Some((head, _, row)) = table.as_mut() {
                    *head = std::mem::take(row);
                }
            }
            Event::End(TagEnd::TableRow) => {
                if let Some((_, rows, row)) = table.as_mut() {
                    rows.push(json!(std::mem::take(row)));
                }
            }
            Event::End(TagEnd::Table) => {
                if let Some((head, rows, _)) = table.take() {
                    blocks.push(json!({ "t": "table", "head": head, "rows": rows }));
                }
            }
            Event::Rule => blocks.push(json!({ "t": "hr" })),
            _ => {}
        }
    }
    (blocks, toc)
}

/// A link to another docs page (`installation`, `./ssr#x`) keeps only its slug so the view builds it with `href()`.
fn target(dest: &str) -> Value {
    if dest.contains("://") || dest.starts_with("mailto:") || dest.starts_with('/') || dest.starts_with('#') {
        return json!({ "url": dest });
    }
    let slug = dest.trim_start_matches("./").split('#').next().unwrap_or_default();
    json!({ "slug": slug })
}

fn push_span(spans: &mut Vec<Value>, text: &str, code: bool, strong: bool, em: bool, link: Option<&Value>) {
    let kind = match (link, code, strong, em) {
        (Some(_), ..) => "a",
        (_, true, ..) => "c",
        (_, _, true, _) => "b",
        (_, _, _, true) => "i",
        _ => "t",
    };
    if let Some(last) = spans.last_mut()
        && last["k"] == kind
        && kind != "c"
        && (kind != "a" || link.is_some_and(|l| l["slug"] == last["slug"] && l["url"] == last["url"]))
    {
        last["x"] = json!(format!("{}{text}", last["x"].as_str().unwrap_or_default()));
        return;
    }
    let mut span = json!({ "k": kind, "x": text });
    if let Some(l) = link {
        span["slug"] = l["slug"].clone();
        span["url"] = l["url"].clone();
    }
    spans.push(span);
}

fn slugify(text: &str) -> String {
    let mut out = String::new();
    for c in text.to_lowercase().chars() {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

fn push_tok(tokens: &mut Vec<Value>, kind: &str, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = tokens.last_mut()
        && last["k"] == kind
    {
        last["x"] = json!(format!("{}{text}", last["x"].as_str().unwrap_or_default()));
        return;
    }
    tokens.push(json!({ "k": kind, "x": text }));
}

/// Splits `code` into lines and highlights each line independently so templates render one row per line.
pub fn highlight_lines(lang: &str, code: &str) -> Vec<Vec<Value>> {
    code.split('\n').map(|line| highlight_code(lang, line)).collect()
}

/// Tokenizes `.sao`, `html`, `rust`, `ts`/`js`, `json`, `toml`, and `bash`/`sh` into `{ k, x }` highlight spans.
pub fn highlight_code(lang: &str, code: &str) -> Vec<Value> {
    let lang_l = lang.trim().to_ascii_lowercase();
    let is_markup = matches!(lang_l.as_str(), "sao" | "html" | "xml" | "");
    let is_shell_or_toml = matches!(lang_l.as_str(), "bash" | "sh" | "zsh" | "toml" | "yaml" | "yml");

    let mut tokens: Vec<Value> = Vec::new();
    let bytes = code.as_bytes();
    let mut i = 0;
    let mut in_tag = false;
    let mut expect_tag_name = false;

    while i < bytes.len() {
        let rest = &code[i..];

        // 1. Comments
        if is_markup && rest.starts_with("{{--") {
            let end = rest.find("--}}").map(|p| p + 4).unwrap_or(rest.len());
            push_tok(&mut tokens, "cm", &rest[..end]);
            i += end;
            continue;
        }
        if rest.starts_with("//") {
            let end = rest.find('\n').unwrap_or(rest.len());
            push_tok(&mut tokens, "cm", &rest[..end]);
            i += end;
            continue;
        }
        if is_shell_or_toml && rest.starts_with('#') {
            let end = rest.find('\n').unwrap_or(rest.len());
            push_tok(&mut tokens, "cm", &rest[..end]);
            i += end;
            continue;
        }

        // 2. Interpolation delimiters {{ }}
        if is_markup && (rest.starts_with("{{") || rest.starts_with("}}")) {
            push_tok(&mut tokens, "op", &rest[..2]);
            i += 2;
            continue;
        }

        // 3. Quoted strings
        let b = bytes[i];
        if b == b'"' || b == b'\'' {
            let quote = b as char;
            let mut end = 1;
            let mut escaped = false;
            for (off, ch) in rest[1..].char_indices() {
                if escaped {
                    escaped = false;
                    continue;
                }
                if ch == '\\' {
                    escaped = true;
                    continue;
                }
                if ch == quote {
                    end = 1 + off + ch.len_utf8();
                    break;
                }
                if ch == '\n' {
                    end = 1 + off;
                    break;
                }
                end = 1 + off + ch.len_utf8();
            }
            push_tok(&mut tokens, "str", &rest[..end]);
            i += end;
            continue;
        }

        // 4. Directives: @name / #directive
        if b == b'@' || (is_markup && b == b'#') {
            let mut end = 1;
            for (off, ch) in rest[1..].char_indices() {
                if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.' {
                    end = 1 + off + ch.len_utf8();
                } else {
                    break;
                }
            }
            if end > 1 {
                push_tok(&mut tokens, "kw", &rest[..end]);
                i += end;
                continue;
            }
        }

        // 5. HTML / .sao tags
        if is_markup && b == b'<' {
            if rest.starts_with("</") {
                push_tok(&mut tokens, "op", "</");
                i += 2;
            } else {
                push_tok(&mut tokens, "op", "<");
                i += 1;
            }
            in_tag = true;
            expect_tag_name = true;
            continue;
        }
        if in_tag && (rest.starts_with("/>") || b == b'>') {
            if rest.starts_with("/>") {
                push_tok(&mut tokens, "op", "/>");
                i += 2;
            } else {
                push_tok(&mut tokens, "op", ">");
                i += 1;
            }
            in_tag = false;
            expect_tag_name = false;
            continue;
        }

        // 6. Numbers
        if b.is_ascii_digit() {
            let mut end = 0;
            for (off, ch) in rest.char_indices() {
                if ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' {
                    end = off + ch.len_utf8();
                } else {
                    break;
                }
            }
            push_tok(&mut tokens, "num", &rest[..end]);
            i += end;
            continue;
        }

        // 7. Identifiers, keywords, types, tag names, attributes
        let ch = rest.chars().next().unwrap();
        if ch.is_ascii_alphabetic() || ch == '_' {
            let mut end = 0;
            for (off, c) in rest.char_indices() {
                if c.is_ascii_alphanumeric() || c == '_' || (in_tag && c == '-') {
                    end = off + c.len_utf8();
                } else {
                    break;
                }
            }
            let word = &rest[..end];
            let kind = if expect_tag_name {
                expect_tag_name = false;
                "tag"
            } else if in_tag && rest[end..].trim_start().starts_with('=') {
                "attr"
            } else if is_keyword(word) {
                "kw"
            } else if is_type_name(word) {
                "ty"
            } else {
                "t"
            };
            push_tok(&mut tokens, kind, word);
            i += end;
            continue;
        }

        // 7b. Bound attributes inside tags (:prop="...")
        if in_tag
            && b == b':'
            && rest[1..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        {
            let mut end = 1;
            for (off, c) in rest[1..].char_indices() {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    end = 1 + off + c.len_utf8();
                } else {
                    break;
                }
            }
            if rest[end..].trim_start().starts_with('=') {
                push_tok(&mut tokens, "attr", &rest[..end]);
                i += end;
                continue;
            }
        }

        // 8. Punctuation / operators vs whitespace/other
        let step = ch.len_utf8();
        let kind = if matches!(
            ch,
            '=' | ':' | '(' | ')' | '{' | '}' | '[' | ']' | '+' | '-' | '*' | '/' | '!' | '&' | '|' | '.'
        ) {
            "op"
        } else {
            "t"
        };
        push_tok(&mut tokens, kind, &rest[..step]);
        i += step;
    }

    tokens
}

fn is_keyword(w: &str) -> bool {
    matches!(
        w,
        "fn" | "pub"
            | "use"
            | "mod"
            | "struct"
            | "enum"
            | "impl"
            | "trait"
            | "for"
            | "in"
            | "let"
            | "mut"
            | "const"
            | "var"
            | "function"
            | "return"
            | "if"
            | "else"
            | "match"
            | "async"
            | "await"
            | "type"
            | "from"
            | "as"
            | "true"
            | "false"
            | "null"
            | "None"
            | "Some"
            | "Ok"
            | "Err"
            | "cargo"
            | "run"
            | "add"
            | "build"
            | "test"
            | "npm"
            | "npx"
            | "cd"
            | "laravel"
            | "export"
            | "new"
            | "void"
    )
}

fn is_type_name(w: &str) -> bool {
    matches!(
        w,
        "string"
            | "number"
            | "boolean"
            | "any"
            | "Record"
            | "Todo"
            | "Item"
            | "Row"
            | "Project"
            | "RouteData"
            | "String"
            | "Vec"
            | "Option"
            | "Result"
            | "Arc"
            | "SaolaPage"
            | "SaolaModule"
            | "SaolaServiceProvider"
            | "ContextRoutes"
            | "ContextSpec"
            | "ContextTarget"
            | "FileLanguageStore"
            | "Request"
            | "Response"
            | "Application"
            | "Params"
            | "Value"
            | "Theme"
            | "Scaffold"
            | "TopAppBar"
            | "NavBar"
            | "NavRail"
            | "NavItem"
            | "ScrollView"
            | "Menu"
            | "MenuItem"
            | "IconButton"
            | "Icon"
            | "Button"
            | "TodoItem"
            | "Card"
            | "DocsNav"
            | "Spans"
            | "CodeBlock"
    ) || (w.len() >= 2
        && w.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && w.chars().any(|c| c.is_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_becomes_blocks_and_spans() {
        let md = "# Title\n\nA **bold** `code` [next](installation) and [web](https://x.dev).\n\n## First step\n\n- one\n- two *it*\n\n```rust\nfn a() {}\n```\n\n| A | B |\n|---|---|\n| 1 | `2` |\n\n### `cargo` run\n";
        let (blocks, toc) = render(md);
        let kinds: Vec<&str> = blocks.iter().map(|b| b["t"].as_str().unwrap()).collect();
        assert_eq!(kinds, ["p", "h", "ul", "code", "table", "h"]);
        let p = &blocks[0]["spans"];
        assert_eq!(p[1], json!({ "k": "b", "x": "bold" }));
        assert_eq!(p[3], json!({ "k": "c", "x": "code" }));
        assert_eq!(
            p[5],
            json!({ "k": "a", "x": "next", "slug": "installation", "url": null })
        );
        assert_eq!(p[7]["url"], "https://x.dev");
        assert_eq!(blocks[2]["items"][1][1], json!({ "k": "i", "x": "it" }));
        assert_eq!(blocks[3]["t"], "code");
        assert_eq!(blocks[3]["lang"], "rust");
        assert_eq!(blocks[3]["text"], "fn a() {}");
        assert_eq!(blocks[3]["lines"].as_array().unwrap().len(), 1);
        assert_eq!(blocks[4]["rows"][0][1][0], json!({ "k": "c", "x": "2" }));
        assert_eq!(
            toc.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(),
            ["first-step", "cargo-run"]
        );
    }

    #[test]
    fn front_matter_is_read() {
        let (meta, body) = front_matter("---\ntitle: Hi: there\ndescription: d\n---\n\n# Hi\n");
        assert_eq!(meta("title").as_deref(), Some("Hi: there"));
        assert_eq!(body.trim(), "# Hi");
    }

    #[test]
    fn missing_locale_falls_back_to_default() {
        let page = load_from(ROOT, "zz", "introduction").expect("fallback to en");
        assert!(page.fallback);
        assert_eq!(page.title, "Introduction");
        let en = load_from(ROOT, "en", "introduction").expect("en page");
        assert!(!en.fallback);
    }

    #[test]
    fn highlights_sao_and_rust_code() {
        let sao = highlight_code("sao", "@state count: number = 0\n<Button label=\"Add\" />");
        assert!(sao.iter().any(|t| t["k"] == "kw" && t["x"] == "@state"));
        assert!(sao.iter().any(|t| t["k"] == "ty" && t["x"] == "number"));
        assert!(sao.iter().any(|t| t["k"] == "tag" && t["x"] == "Button"));
        assert!(sao.iter().any(|t| t["k"] == "attr" && t["x"] == "label"));
        assert!(sao.iter().any(|t| t["k"] == "str" && t["x"] == "\"Add\""));

        let rust = highlight_code("rust", "pub fn show() -> Response { todo!() }");
        assert!(rust.iter().any(|t| t["k"] == "kw" && t["x"] == "pub"));
        assert!(rust.iter().any(|t| t["k"] == "ty" && t["x"] == "Response"));
        let lines = highlight_lines("sao", "@state a: number = 0\n\n<template />");
        assert_eq!(lines.len(), 3);
        assert!(lines[1].is_empty());
        assert!(lines[2].iter().any(|t| t["k"] == "tag" && t["x"] == "template"));
    }
}
