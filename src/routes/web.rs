use laravel::prelude::*;

use crate::modules::home;

pub fn routes(route: &mut Router) {
    route.get("/robots.txt", home::robots);
    route.get("/sitemap.xml", home::sitemap);
    route.get("/_saola/context/{context}", home::context);

    route.fallback(async || laravel::abort(404));
}
