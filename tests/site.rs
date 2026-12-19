use laravel::testing::prelude::*;

#[laravel::test]
async fn home_renders_in_every_language(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("One codebase. Every platform.");
    app.get("/vi")
        .await
        .assert_ok()
        .assert_see("Một mã nguồn. Mọi nền tảng.");
}

#[laravel::test]
async fn a_docs_page_lists_its_translations(app: Application) {
    app.get("/vi/docs/introduction")
        .await
        .assert_ok()
        .assert_see(r#"<html lang="vi">"#)
        .assert_see(r#"hreflang="en" href="#)
        .assert_see("Saola UI");
}

#[laravel::test]
async fn all_docs_pages_render_complete_content_in_both_languages(app: Application) {
    let nav: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string("resources/docs/nav.json").unwrap()).unwrap();
    let mut slugs = Vec::new();
    for section in nav.as_array().unwrap() {
        for slug in section["pages"].as_array().unwrap() {
            slugs.push(slug.as_str().unwrap().to_string());
        }
    }
    assert_eq!(slugs.len(), 42);
    for slug in slugs {
        for prefix in ["", "/vi"] {
            let res = app.get(format!("{prefix}/docs/{slug}")).await;
            res.assert_ok();
            let body = res.text();
            assert!(
                !body.contains("Content coming soon"),
                "{prefix}/docs/{slug} still contains placeholder text"
            );
            assert!(
                !body.contains(r#"class="notice""#),
                "{prefix}/docs/{slug} unexpectedly fell back to English"
            );
        }
    }
}

#[laravel::test]
async fn unknown_docs_pages_are_missing(app: Application) {
    app.get("/docs/nope").await.assert_not_found();
}

#[laravel::test]
async fn the_sitemap_lists_both_languages(app: Application) {
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/vi/docs/introduction")
        .assert_see("/vi/docs/saola-ui")
        .assert_see(r#"hreflang="x-default""#);
}

#[laravel::test]
async fn apps_get_the_site_settings_with_the_context(app: Application) {
    app.get("/_saola/context/web")
        .await
        .assert_ok()
        .assert_see("\"rp\":\"\"")
        .assert_see("\"locale\":\"en\"");
    app.get("/_saola/context/nope").await.assert_not_found();
}

#[laravel::test]
async fn all_ui_groups_render_in_both_languages(app: Application) {
    app.get("/ui").await.assert_redirect();
    app.get("/vi/ui").await.assert_redirect();
    app.get("/ui/nope").await.assert_not_found();
    for slug in [
        "foundation",
        "layout",
        "actions",
        "inputs",
        "navigation",
        "data",
        "feedback",
        "overlays",
        "chat",
    ] {
        for prefix in ["", "/vi"] {
            app.get(format!("{prefix}/ui/{slug}")).await.assert_ok();
        }
    }
}
