pub mod catalog;

use laravel::http::{Redirect, Request, Response};
use laravel::prelude::*;
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde_json::json;

use crate::modules::{LOCALES, Locale, seo};

pub struct Ui;

impl SaolaModule for Ui {
    fn name(&self) -> &'static str {
        "ui"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if !ctx.is("web") {
            return;
        }
        for locale in LOCALES {
            ctx.get(&format!("{}/ui", locale.path), move || index(locale))
                .name(&format!("{}ui.index", locale.route));
            ctx.get(
                &format!("{}/ui/{{group}}", locale.path),
                move |Params(group): Params<String>, request: Request| show(locale, group, request),
            )
            .name(&format!("{}ui.show", locale.route))
            .page("web.modules.ui.show");
        }
    }
}

async fn index(locale: Locale) -> laravel::Result<Response> {
    let first = catalog::group_slugs().into_iter().next().unwrap_or("foundation");
    Ok(Redirect::to(format!("{}/ui/{first}", locale.path)).into_response())
}

async fn show(locale: Locale, group_slug: String, request: Request) -> laravel::Result<Response> {
    let group = catalog::find_group(locale.code, &group_slug).or_abort(404)?;
    let groups = catalog::groups(locale.code);
    let at = groups.iter().position(|g| g.slug == group_slug).unwrap_or(0);
    let title = format!("{} — Saola UI", group.title);
    let seo = seo(&locale, &format!("/ui/{group_slug}"));
    let data = json!({
        // The router supplies "group" as a slug during hydration. Keep the object separate.
        "currentGroup": group,
        "groups": groups,
        "searchItems": catalog::search_index(locale.code),
        "prev": at.checked_sub(1).and_then(|i| groups.get(i)),
        "next": groups.get(at + 1),
        "seo": seo,
    });
    Ok(SaolaPage::new("web", "web.modules.ui.show", data)
        .title(title)
        .locale(locale.code)
        .site(locale.site())
        .respond(&request)
        .await)
}
