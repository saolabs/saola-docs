use laravel::testing::prelude::*;

#[laravel::test]
async fn every_example_page_renders_in_every_language(app: Application) {
    for prefix in ["", "/vi"] {
        for page in ["", "/lamson", "/music", "/chat", "/dashboard", "/pricing", "/settings"] {
            // the wrapper only appears when the server rendered the view; a failed SSR falls back to an empty shell
            app.get(&format!("{prefix}/examples{page}"))
                .await
                .assert_ok()
                .assert_see(" ex\"");
        }
    }
}
