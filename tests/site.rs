use laravel::testing::prelude::*;

fn production() -> Application {
    app::testing::configure()
        .with_env("APP_ENV", "production")
        .with_env("APP_URL", "https://aihope.fyi")
        .create()
}

#[laravel::test(app = production)]
async fn production_accepts_the_campaign_and_laravel_cloud_hosts(app: Application) {
    for host in ["aihope.fyi", "www.aihope.fyi", "aihope.laravel.cloud"] {
        app.get("/")
            .header("host", host)
            .await
            .assert_ok()
            .assert_see("A proposal from Human Oversight");
    }
}

#[laravel::test(app = production)]
async fn production_rejects_unrelated_and_lookalike_hosts(app: Application) {
    for host in [
        "unrelated.example",
        "aihope.laravel.cloud.attacker.example",
        "other.laravel.cloud",
    ] {
        app.get("/").header("host", host).await.assert_bad_request();
    }
}

#[laravel::test]
async fn the_homepage_renders_without_session_cookies(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("AIhope.fyi")
        .assert_see("A proposal from Human Oversight")
        .assert_see("Developed & Hosted by Clordo")
        .assert_header("content-type", "text/html; charset=utf-8")
        .assert_header_missing("set-cookie");
}

#[laravel::test]
async fn public_assets_are_served(app: Application) {
    app.get("/assets/site.css")
        .await
        .assert_ok()
        .assert_see("#13299a");
}

#[laravel::test]
async fn the_planned_pages_are_real_html_routes(app: Application) {
    for path in [
        "/proposal/",
        "/what-is-rsi/",
        "/human-oversight/",
        "/prevent-extinction/",
        "/policy/sanders-casar/",
        "/on-the-record/",
        "/posters/",
        "/learn/",
        "/act/",
        "/updates/",
        "/about/",
        "/contribute/",
        "/privacy/",
        "/corrections/",
        "/sources/",
        "/faq/",
    ] {
        app.get(path)
            .await
            .assert_ok()
            .assert_header_missing("set-cookie");
    }
    app.get("/proposal").await.assert_ok();
    app.get("/does-not-exist")
        .await
        .assert_not_found()
        .assert_see("This page isn’t here.");
}

#[laravel::test]
async fn the_site_links_the_supplied_destinations_without_loading_players(app: Application) {
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see_html("href=\"https://buttondown.com/aihope\"");
    app.get("/learn/")
        .await
        .assert_ok()
        .assert_see_html("69lmLakvDdE")
        .assert_see_html("ai-2027.com")
        .assert_dont_see_html("<iframe");
    app.get("/posters/")
        .await
        .assert_ok()
        .assert_see("Anyone may reuse")
        .assert_see_html("tormiller.net");
}

#[laravel::test]
async fn the_feed_and_poster_downloads_have_the_right_response_types(app: Application) {
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/rss+xml; charset=utf-8");
    app.get("/media/prevent-extinction-a4.pdf")
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header(
            "content-disposition",
            "attachment; filename=\"prevent-extinction-a4.pdf\"",
        );
}
