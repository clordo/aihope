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
            .assert_see("Keep humans");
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
async fn the_footer_links_the_code_and_text_licenses(app: Application) {
    for path in ["/", "/about/", "/privacy/"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_see("Code MIT")
            .assert_see("Text CC BY 4.0")
            .assert_see_html("blob/main/LICENSE\"")
            .assert_see_html("blob/main/LICENSE-CONTENT.md");
    }
}

#[laravel::test]
async fn the_homepage_renders_without_session_cookies(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("ai hope")
        .assert_see("Keep humans")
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
    let manifest: Vec<serde_json::Value> =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/site.json"))).unwrap();
    let css = manifest
        .iter()
        .find(|item| item["content_type"] == "text/css; charset=utf-8")
        .unwrap();
    app.get(css["path"].as_str().unwrap())
        .await
        .assert_ok()
        .assert_header("content-type", "text/css; charset=utf-8")
        .assert_header("cache-control", "public, max-age=31536000, immutable")
        .assert_see(".youtube-player iframe");
}

#[laravel::test]
async fn the_remaining_pages_are_real_html_routes(app: Application) {
    for path in [
        "/what-is-rsi/",
        "/human-oversight/",
        "/prevent-extinction/",
        "/on-the-record/",
        "/posters/",
        "/updates/",
        "/about/",
        "/contribute/",
        "/privacy/",
        "/corrections/",
        "/sources/",
    ] {
        app.get(path)
            .await
            .assert_ok()
            .assert_header_missing("set-cookie");
    }
    app.get("/what-is-rsi").await.assert_ok();
    app.get("/does-not-exist")
        .await
        .assert_not_found()
        .assert_see("This page isn’t here.");
}

#[laravel::test]
async fn the_site_renders_native_youtube_embeds_and_the_supplied_links(app: Application) {
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see_html("buttondown.com");
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html("69lmLakvDdE")
        .assert_see_html("ai-2027.com")
        .assert_see("Lex Fridman Podcast #506")
        .assert_see("This might be the worst AI warning we get.")
        .assert_dont_see("We are no longer in control of the AI situation.")
        .assert_see_html("https://www.youtube-nocookie.com/embed/69lmLakvDdE")
        .assert_see_html("https://www.youtube-nocookie.com/embed/xFYUo0ZmK-A")
        .assert_see_html("https://www.youtube-nocookie.com/embed/NzBelP6Srgo")
        .assert_see_html("https://www.youtube-nocookie.com/embed/5KVDDfAkRgc")
        .assert_see_html("https://www.youtube-nocookie.com/embed/SX5bS9kyXn0")
        .assert_see(
            "Water, food, or electrical cyber disruption possible in next 60 days: Microsoft",
        )
        .assert_see("CNN · Anderson Cooper 360")
        .assert_see("Cooper’s question")
        .assert_see("give no 60-day timeline")
        .assert_see_html("https://transcripts.cnn.com/show/acd/date/2026-12-11/segment/01")
        .assert_see_html(
            "https://fortune.com/2026/12/10/microsoft-brad-smith-interview-ai-safety-accident-risk/",
        )
        .assert_see_html("https://aka.ms/AISafetyPolicyPaper")
        .assert_dont_see("Microsoft warns that a cyber disruption could happen in the next 60 days")
        .assert_dont_see_html("https://www.youtube.com/embed/")
        .assert_see_html("<iframe")
        .assert_dont_see_html("i.ytimg.com")
        .assert_dont_see_html("data-play")
        .assert_dont_see("A video shared by Tor Miller")
        .assert_dont_see("A proposal from Human Oversight")
        .assert_dont_see_html("data-filter");
    app.get("/what-is-rsi/")
        .await
        .assert_ok()
        .assert_see_html("https://www.youtube-nocookie.com/embed/5KVDDfAkRgc")
        .assert_dont_see_html("https://www.youtube.com/embed/");
    app.get("/privacy/")
        .await
        .assert_ok()
        .assert_see("youtube-nocookie.com");
    app.get("/posters/")
        .await
        .assert_ok()
        .assert_see("Anyone may reuse")
        .assert_see_html("tormiller.net");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Anderson Cooper 360 transcript, December 11, 2026")
        .assert_see("within 60 days")
        .assert_see("AI Safety Can’t Wait");
}

#[laravel::test]
async fn old_pages_redirect_to_the_simplified_content(app: Application) {
    for (path, destination) in [
        ("/proposal/", "/what-is-rsi/"),
        ("/faq/", "/what-is-rsi/"),
        ("/learn/", "/#watch"),
        ("/act/", "/#get-involved"),
    ] {
        app.get(path).await.assert_redirect_to(destination);
    }
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_dont_see("/proposal/")
        .assert_dont_see("/faq/")
        .assert_dont_see("/learn/")
        .assert_dont_see("/act/");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("Brad Smith")
        .assert_dont_see_html("<input")
        .assert_dont_see("Search by speaker");
}

#[laravel::test]
async fn new_sourced_material_stays_attributed_and_limited(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("produced by 80,000 Hours")
        .assert_see_html("https://www.youtube-nocookie.com/embed/xFYUo0ZmK-A")
        .assert_dont_see_html("youtube-nocookie.com/embed/-Ef0ocEoBCs")
        .assert_dont_see_html("youtube-nocookie.com/embed/QQUfMHx5Aug")
        .assert_dont_see_html("youtube-nocookie.com/embed/s0qUNvgFgHg");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("high risk of an AI takeover")
        .assert_see("subjective opinion")
        .assert_see("extremely low confidence")
        .assert_see("speaking only for himself")
        .assert_see("incoming Senate Democratic caucus voted")
        .assert_see("A caucus vote is not enactment")
        .assert_see_html("watch?v=-Ef0ocEoBCs&amp;t=14m26s")
        .assert_dont_see("CAISSI")
        .assert_dont_see("build its own successor");
    app.get("/human-oversight/")
        .await
        .assert_ok()
        .assert_see("January 1, 2027")
        .assert_see("not confirmed on an official page")
        .assert_see("does not require a pause");
    app.get("/prevent-extinction/")
        .await
        .assert_ok()
        .assert_see("does not establish a path to extinction")
        .assert_see("rather than stealing answer keys");
    app.get("/what-is-rsi/")
        .await
        .assert_ok()
        .assert_see("Existing evidence is very uncertain");
    app.get("/corrections/")
        .await
        .assert_ok()
        .assert_see("production of 80,000 Hours");
    app.get("/contribute/")
        .await
        .assert_ok()
        .assert_see("senate.gov")
        .assert_see("not a law");
}

#[laravel::test]
async fn verified_petitions_are_linked_without_stale_or_draft_claims(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Campaigns & letters")
        .assert_see("Petition the UN to Impose AI Safety Regulations")
        .assert_see("Humanity First: The Human–AI Constitution Proposal")
        .assert_see("Build a World Where AI Serves the Good")
        .assert_see("Don’t let AI build smarter AI on its own (Humans in Control)")
        .assert_see_html("petition-the-un-to-impose-ai-safety-regulations")
        .assert_see_html("humanity-first-the-human-ai-constitution-proposal")
        .assert_see_html("build-a-world-where-ai-serves-the-good")
        .assert_see_html("humansincontrol.org")
        .assert_dont_see("Ban Ki-moon")
        .assert_dont_see("Absolute Zero")
        .assert_dont_see("AlphaTensor")
        .assert_dont_see("AlphaEvolve")
        .assert_dont_see("one in every four")
        .assert_dont_see("Ban RSI for 100 Years")
        .assert_dont_see("Prevent Annihilation");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see(
            "Measurements for understanding the pace of AI development inside frontier labs",
        )
        .assert_see("Testimony of Chris Painter (METR), Rogue AI hearing")
        .assert_see("Humans in Control Incorporated");
    app.get("/posters/")
        .await
        .assert_ok()
        .assert_see("Prevent Extinction")
        .assert_dont_see("Ban RSI for 100 Years")
        .assert_dont_see("Prevent Annihilation");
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
