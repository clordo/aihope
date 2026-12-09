use laravel::testing::prelude::*;

#[laravel::test]
async fn the_homepage_renders_without_session_cookies(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_view_is("home")
        .assert_see("aihope.fyi")
        .assert_header("content-type", "text/html; charset=utf-8")
        .assert_header_missing("set-cookie");
}

#[laravel::test]
async fn public_assets_are_served(app: Application) {
    app.get("/assets/site.css")
        .await
        .assert_ok()
        .assert_see("font-family: system-ui, sans-serif;");
}
