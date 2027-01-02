use laravel::http::{Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

use crate::modules::docs::content;
use crate::modules::ui::catalog;
use crate::modules::{LOCALES, Locale, app_url, seo};

pub struct Home;

/// The `.sao` shown on the home page. Sent as data so the view prints it as text on every platform.
const SNIPPET: &str = r#"@prop todos: Todo[] = []
@state title: string = ''

<template>
  <form @submit.prevent(add())>
    <input @bind(title) placeholder="New task">
    <button>Add</button>
  </form>
  <ul>
    <li #foreach="todos as todo" #key="todo.id">
      {{ todo.title }}
    </li>
  </ul>
</template>"#;

impl SaolaModule for Home {
    fn name(&self) -> &'static str {
        "home"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if ctx.is("web") {
            for locale in LOCALES {
                let path = if locale.path.is_empty() { "/" } else { locale.path };
                ctx.get(path, move |request: Request| show(locale, request))
                    .name(&format!("{}home", locale.route))
                    .page("web.modules.home.index");
            }
        }
    }
}

async fn show(locale: Locale, request: Request) -> laravel::Result<Response> {
    let first = content::slugs().into_iter().next().unwrap_or_default();
    let snippet_lines = content::highlight_lines("sao", SNIPPET);
    Ok(SaolaPage::new(
        "web",
        "web.modules.home.index",
        json!({
            "start": first,
            "snippet": SNIPPET,
            "snippetLines": snippet_lines,
            "heroImage": "/images/hero-platforms.png",
            "uiGroups": catalog::groups(locale.code),
            "seo": seo(&locale, "")
        }),
    )
    .title("Saola")
    .locale(locale.code)
    .site(locale.site())
    .respond(&request)
    .await)
}

/// `GET /_saola/context/{context}`: the shared state a client switching context, or a native app that never loads a page,
/// asks for. Apps start in the default language, so `__site` is that locale's.
pub async fn context(Params(context): Params<String>, request: Request) -> laravel::Result<Response> {
    saola_kit::page::context_state_with_site(&request, &context, "", LOCALES[0].site()).await
}

pub async fn robots() -> Response {
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /api/\n\nSitemap: {}/sitemap.xml\n",
        app_url()
    );
    ([("content-type", "text/plain; charset=utf-8")], body).into_response()
}

/// Every page in every language, each listing its translations (`xhtml:link hreflang`).
pub async fn sitemap() -> Response {
    let suffixes = [String::new(), "/downloads".to_owned()]
        .into_iter()
        .chain(content::slugs().into_iter().map(|s| format!("/docs/{s}")));
    let mut urls = String::new();
    for suffix in suffixes {
        let links: String = LOCALES
            .iter()
            .map(|l| {
                format!(
                    "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\"/>\n",
                    l.code,
                    l.url(&suffix)
                )
            })
            .chain(std::iter::once(format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\"/>\n",
                LOCALES[0].url(&suffix)
            )))
            .collect();
        for locale in LOCALES {
            urls.push_str(&format!(
                "  <url>\n    <loc>{}</loc>\n{links}  </url>\n",
                locale.url(&suffix)
            ));
        }
    }
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n{urls}</urlset>\n"
    );
    ([("content-type", "application/xml; charset=utf-8")], xml).into_response()
}
