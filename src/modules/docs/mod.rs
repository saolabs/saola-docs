pub mod content;

use laravel::http::{Redirect, Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

use crate::modules::{LOCALES, Locale, seo};

pub struct Docs;

impl SaolaModule for Docs {
    fn name(&self) -> &'static str {
        "docs"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if !ctx.is("web") {
            return;
        }
        for locale in LOCALES {
            ctx.get(&format!("{}/docs", locale.path), move || index(locale))
                .name(&format!("{}docs.index", locale.route));
            ctx.get(
                &format!("{}/docs/{{slug}}", locale.path),
                move |Params(slug): Params<String>, request: Request| show(locale, slug, request),
            )
            .name(&format!("{}docs.show", locale.route))
            .page("web.modules.docs.show");
        }
    }
}

async fn index(locale: Locale) -> laravel::Result<Response> {
    let first = content::slugs().into_iter().next().unwrap_or_default();
    Ok(Redirect::to(format!("{}/docs/{first}", locale.path)).into_response())
}

async fn show(locale: Locale, slug: String, request: Request) -> laravel::Result<Response> {
    let page = content::load(locale.code, &slug).or_abort(404)?;
    let slugs = content::slugs();
    let at = slugs.iter().position(|s| *s == slug).unwrap_or(0);
    let link = |s: &String| json!({ "slug": s, "title": content::title(locale.code, s) });
    let nav_sections = content::nav();
    let section = nav_sections
        .iter()
        .find(|sec| sec.pages.iter().any(|p| p == &slug))
        .map(|sec| sec.section.clone())
        .unwrap_or_default();
    let nav: Vec<_> = nav_sections
        .iter()
        .map(|section| json!({ "section": section.section, "pages": section.pages.iter().map(link).collect::<Vec<_>>() }))
        .collect();
    let title = format!("{} — Saola", page.title);
    let mut seo = seo(&locale, &format!("/docs/{slug}"));
    if page.fallback {
        // An untranslated page is the default-language text: let search engines index that one only.
        seo["canonical"] = seo["default"].clone();
    }
    let data = json!({
        "page": page,
        "section": section,
        "nav": nav,
        "searchItems": content::search_index(locale.code),
        "prev": at.checked_sub(1).map(|i| link(&slugs[i])),
        "next": slugs.get(at + 1).map(link),
        "seo": seo,
    });
    Ok(SaolaPage::new("web", "web.modules.docs.show", data)
        .title(title)
        .locale(locale.code)
        .site(locale.site())
        .respond(&request)
        .await)
}
