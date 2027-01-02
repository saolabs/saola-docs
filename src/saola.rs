//! One `web` context serves the site and every packaged app (Tauri desktop, SwiftUI, Compose); `api` is for the apps.
use saola_kit::SaolaServiceProvider;
use saola_kit::context::{ContextSpec, ContextTarget};

use crate::modules::{docs::Docs, downloads::Downloads, examples::Examples, home::Home, ui::Ui};

pub fn provider() -> SaolaServiceProvider {
    SaolaServiceProvider::new()
        .with_context(ContextSpec::new("web").with_target(ContextTarget::WebHydrate))
        .with_context(
            ContextSpec::new("api")
                .with_prefix("/api")
                .with_target(ContextTarget::Api),
        )
        .with_module(Home)
        .with_module(Docs)
        .with_module(Ui)
        .with_module(Examples)
        .with_module(Downloads)
        .with_minijinja_helpers()
}
