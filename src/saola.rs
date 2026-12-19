//! One `web` context serves the site and every packaged app (Tauri desktop, SwiftUI, Compose); `api` is for the apps.
use std::sync::Arc;

use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};
use saola_kit::i18n::FileLanguageStore;

use crate::modules::{docs::Docs, examples::Examples, home::Home, ui::Ui};

pub fn provider() -> SaolaServiceProvider {
    SaolaServiceProvider::new()
        .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
        .with_context(
            ContextSpec::new("api")
                .with_prefix("/api")
                .with_target(ContextTarget::Api),
        )
        // `lang/<locale>/<context>.json` is the `<context>.*` branch; each context's client gets only its own.
        // ponytail: drop once saola-kit > 0.6.1 is out (it reads `<project>/lang` by default).
        .with_language_store(Arc::new(FileLanguageStore::new("lang")))
        .with_module(Home)
        .with_module(Docs)
        .with_module(Ui)
        .with_module(Examples)
        .with_minijinja_helpers()
}
