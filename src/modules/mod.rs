pub mod docs;
pub mod downloads;
pub mod examples;
pub mod home;
pub mod ui;

use serde_json::{Value, json};

/// Interface languages: code, name in that language, URL prefix, route-name prefix. The first one is the default and has no prefix.
pub const LOCALES: [Locale; 2] = [
    Locale {
        code: "en",
        name: "English",
        path: "",
        route: "",
    },
    Locale {
        code: "vi",
        name: "Tiếng Việt",
        path: "/vi",
        route: "vi.",
    },
];

#[derive(Clone, Copy)]
pub struct Locale {
    pub code: &'static str,
    pub name: &'static str,
    pub path: &'static str,
    pub route: &'static str,
}

impl Locale {
    /// Path of `suffix` (`""` for the home page, `/docs/x` …) in this language.
    pub fn url(&self, suffix: &str) -> String {
        let path = format!("{}{}", self.path, suffix);
        let path = if path.is_empty() { "/".to_owned() } else { path };
        format!("{}{}", app_url(), path)
    }

    /// `__site` of every page: what layouts need to stay in the visitor's language.
    pub fn site(&self) -> Value {
        json!({ "locale": self.code, "rp": self.route, "url": app_url() })
    }
}

pub fn app_url() -> String {
    laravel::config().app.url.trim_end_matches('/').to_owned()
}

/// Canonical URL and every language version of one page, for `<link rel=alternate hreflang>` and the language menu.
pub fn seo(locale: &Locale, suffix: &str) -> Value {
    let alternates: Vec<Value> = LOCALES
        .iter()
        .map(|l| json!({ "locale": l.code, "name": l.name, "url": l.url(suffix), "current": l.code == locale.code }))
        .collect();
    json!({ "canonical": locale.url(suffix), "language": locale.name, "alternates": alternates, "default": LOCALES[0].url(suffix) })
}
