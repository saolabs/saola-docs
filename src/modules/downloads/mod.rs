use laravel::http::{Request, Response};
use saola_kit::context::ContextRoutes;
use saola_kit::module::SaolaModule;
use saola_kit::page::SaolaPage;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::modules::{LOCALES, Locale, seo};

/// `/downloads`: the packaged apps. Only the website has this page and its menu entries.
pub struct Downloads;

const RELEASES: &str = "https://github.com/saolabs/saola-docs/releases";

/// Order of the cards. A system without files in `resources/downloads.json` is shown as not available yet.
const SYSTEMS: [(&str, &str); 5] = [
    ("macos", "macOS"),
    ("windows", "Windows"),
    ("linux", "Linux"),
    ("android", "Android"),
    ("ios", "iPhone, iPad"),
];

/// Written by `npm run downloads`; the files themselves are attached to the GitHub release `v<version>`.
#[derive(Deserialize)]
struct Manifest {
    version: String,
    date: String,
    files: Vec<File>,
}

#[derive(Deserialize)]
struct File {
    os: String,
    label: String,
    name: String,
    size: u64,
    sha256: String,
}

fn manifest() -> Manifest {
    serde_json::from_str(include_str!("../../../resources/downloads.json")).expect("resources/downloads.json")
}

impl SaolaModule for Downloads {
    fn name(&self) -> &'static str {
        "downloads"
    }

    fn routes(&self, ctx: &mut ContextRoutes<'_>) {
        if !ctx.is("web") {
            return;
        }
        for locale in LOCALES {
            // No `.page(..)`: that table of pages is what the apps are built with, and they must not have this one.
            ctx.get(&format!("{}/downloads", locale.path), move |request: Request| {
                index(locale, request)
            })
            .name(&format!("{}downloads.index", locale.route));
        }
    }
}

async fn index(locale: Locale, request: Request) -> laravel::Result<Response> {
    let manifest = manifest();
    let file = |f: &File| {
        json!({
            "label": f.label,
            "name": f.name,
            "size": size(f.size, locale.code),
            "sha256": f.sha256,
            "url": format!("{RELEASES}/download/v{}/{}", manifest.version, f.name),
        })
    };
    let systems: Vec<Value> = SYSTEMS
        .iter()
        .map(|(os, name)| {
            let files: Vec<Value> = manifest.files.iter().filter(|f| f.os == *os).map(file).collect();
            json!({ "os": os, "name": name, "files": files })
        })
        .collect();
    let data = json!({
        "version": manifest.version,
        "date": manifest.date,
        "systems": systems,
        "files": manifest.files.iter().map(file).collect::<Vec<_>>(),
        "releases": RELEASES,
        "seo": seo(&locale, "/downloads"),
    });
    Ok(SaolaPage::new("web", "web.modules.downloads.index", data)
        .title("Saola")
        .locale(locale.code)
        .site(locale.site())
        .respond(&request)
        .await)
}

fn size(bytes: u64, locale: &str) -> String {
    let text = format!("{:.1} MB", bytes as f64 / 1e6);
    if locale == "vi" { text.replace('.', ",") } else { text }
}
