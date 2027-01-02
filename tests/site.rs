use laravel::testing::prelude::*;

#[laravel::test]
async fn home_renders_in_every_language(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("One codebase. Every platform.")
        .assert_see("Flutter")
        .assert_see("React Native")
        .assert_see("Next.js / React")
        .assert_see("Vue / Nuxt")
        .assert_see("107.77 KB");
    app.get("/vi")
        .await
        .assert_ok()
        .assert_see("Một codebase. Mọi nền tảng.")
        .assert_see("Flutter")
        .assert_see("So sánh hệ sinh thái")
        .assert_see("107.77 KB");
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
            let path = format!("{prefix}/ui/{slug}");
            let response = app.get(&path).await;
            response.assert_ok();
            let html = response.text();
            // The URL param "group" is a string. The client needs a separate object for metadata.
            let (_, script) = html.split_once("window.APP_CONFIGS = ").unwrap();
            let (payload, _) = script.split_once(";</script>").unwrap();
            let boot: serde_json::Value = serde_json::from_str(payload).unwrap();
            let instances = &boot["view"]["ssrData"]["web.modules.ui.show"]["instances"];
            let data = &instances.as_object().unwrap().values().next().unwrap()["data"];
            assert!(data.get("group").is_none(), "{path}: route parameter collision");
            let group = &data["currentGroup"];
            assert_eq!(group["slug"], slug);
            let title = group["title"].as_str().unwrap().replace('&', "&amp;");
            assert!(!title.is_empty(), "{path}");
            assert!(html.contains(&format!("<title>{title} — Saola UI</title>")), "{path}");
        }
    }
}

#[laravel::test]
async fn downloads_are_on_the_website_only(app: Application) {
    for (path, title, menu) in [
        ("/downloads", "Download Saola", "Download"),
        ("/vi/downloads", "Tải Saola về máy", "Tải về"),
    ] {
        app.get(path)
            .await
            .assert_ok()
            .assert_see(&format!("<title>{title} — Saola</title>"))
            .assert_see(menu);
    }
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string("resources/downloads.json").unwrap()).unwrap();
    let page = app.get("/downloads").await;
    for file in manifest["files"].as_array().unwrap() {
        let url = format!(
            "/releases/download/v{}/{}",
            manifest["version"].as_str().unwrap(),
            file["name"].as_str().unwrap()
        );
        page.assert_see(&url).assert_see(file["sha256"].as_str().unwrap());
    }
    // The menu links to it from every page, and the table of pages the apps are built with does not have it.
    let html = app.get("/").await.text();
    assert!(html.contains(r#"href="/downloads""#), "no Download entry in the menu");
    let (_, script) = html.split_once("window.APP_CONFIGS = ").unwrap();
    let boot: serde_json::Value = serde_json::from_str(script.split_once(";</script>").unwrap().0).unwrap();
    let routes = boot["router"]["routes"].as_array().expect("routes");
    assert!(routes.iter().any(|r| r["name"] == "web.examples.index"));
    assert!(!routes.iter().any(|r| r["name"].as_str().unwrap().contains("downloads")));
}
