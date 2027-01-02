use chrono::{DateTime, FixedOffset};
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
        "/videos/",
        "/updates/anthropic-hunger-strike/",
        "/updates/four-states-ai-lawsuit/",
        "/updates/alliance-sf-pi-motion/",
        "/updates/openai-eim1-goal-drift/",
        "/updates/anthropic-speed-limit-pilot/",
        "/updates/anthropic-ai-rd-automation/",
        "/updates/anthropic-aird-risk-update/",
        "/updates/house-ai-framework-wiener/",
        "/updates/suleyman-ai-oversight-december-30/",
        "/updates/ai-oversight-december-31/",
        "/updates/ai-oversight-january-1/",
        "/updates/metr-anthropic-assessments/",
        "/updates/fmf-accord-progress/",
        "/human-oversight/",
        "/prevent-extinction/",
        "/on-the-record/",
        "/share/",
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
async fn the_site_offers_watch_links_without_loading_youtube(app: Application) {
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see_html("buttondown.com");
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html("href=\"#get-involved\"")
        .assert_see_html("buttondown.com")
        .assert_see("Browse all videos")
        .assert_see_html("watch?v=5KVDDfAkRgc")
        .assert_dont_see_html("69lmLakvDdE")
        .assert_dont_see_html("<iframe")
        .assert_see_html("ai-2027.com");
    app.get("/videos/")
        .await
        .assert_ok()
        .assert_see_html("69lmLakvDdE")
        .assert_see("Lex Fridman Podcast #506")
        .assert_see("This might be the worst AI warning we get.")
        .assert_dont_see("We are no longer in control of the AI situation.")
        .assert_see_html("watch?v=69lmLakvDdE")
        .assert_see_html("watch?v=xFYUo0ZmK-A")
        .assert_see_html("watch?v=NzBelP6Srgo")
        .assert_see_html("watch?v=5KVDDfAkRgc")
        .assert_see_html("watch?v=SX5bS9kyXn0")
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
        .assert_dont_see_html("<iframe")
        .assert_dont_see_html("i.ytimg.com")
        .assert_dont_see("A video shared by Tor Miller")
        .assert_dont_see("A proposal from Human Oversight")
        .assert_dont_see_html("data-filter");
    app.get("/what-is-rsi/")
        .await
        .assert_ok()
        .assert_see_html("watch?v=5KVDDfAkRgc")
        .assert_see("Last reviewed")
        .assert_dont_see_html("<iframe");
    app.get("/privacy/")
        .await
        .assert_ok()
        .assert_see("youtube-nocookie.com");
    app.get("/share/")
        .await
        .assert_ok()
        .assert_see("Anyone may reuse")
        .assert_see_html("tormiller.net");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Forecast scenario")
        .assert_see("Company statement")
        .assert_see("Reporting")
        .assert_see_html("id=\"senate-text\"")
        .assert_see("Anderson Cooper 360 transcript, December 11, 2026")
        .assert_see("within 60 days")
        .assert_see("AI Safety Can’t Wait")
        .assert_see("If Anyone Builds It, Everyone Dies: Why Superhuman AI Would Kill Us All")
        .assert_see_html("id=\"if-anyone-builds-it\"")
        .assert_see_html("https:&#x2f;&#x2f;www.ifanyonebuildsit.dev&#x2f;");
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
    for path in ["/posters/", "/posters"] {
        app.get(path)
            .await
            .assert_status(301)
            .assert_redirect_to("/share/");
    }
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/share/")
        .assert_dont_see("/posters/")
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
    app.get("/videos/")
        .await
        .assert_ok()
        .assert_see("produced by 80,000 Hours")
        .assert_see_html("watch?v=xFYUo0ZmK-A")
        .assert_dont_see_html("watch?v=-Ef0ocEoBCs")
        .assert_dont_see_html("watch?v=QQUfMHx5Aug")
        .assert_dont_see_html("watch?v=s0qUNvgFgHg");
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
        .assert_see("took effect on January 1, 2027")
        .assert_dont_see("not confirmed on an official page")
        .assert_see("does not require a pause")
        .assert_see("It is not a cap in force")
        .assert_see("the capacity to enforce a cap on the development and use of RSI")
        .assert_see("the ability to enforce a cap on the development and use of RSI")
        .assert_see("would temporarily halt self-improving AI")
        .assert_see("require developers to create emergency shutdown protocols for RSI")
        .assert_see("It is not an RSI ban")
        .assert_see("Neither is enacted")
        .assert_see("Introduced bills are not law")
        .assert_see("RSI Safety Act of 2026")
        .assert_see("H.R. 11157")
        .assert_see("Automation of Frontier AI Research and Development Disclosure Program")
        .assert_see("This is a disclosure bill. It is not a ban, and it is not enacted.")
        .assert_see("FRONTIER Act 2.0")
        .assert_see("This is a discussion draft. It is not an introduced bill, it is not a ban, and a press release is not enactment.")
        .assert_see("Automated AI research and development, including recursive self-improvement, is its own category of catastrophic risk.")
        .assert_see("does not use the phrase “recursive self-improvement.”")
        .assert_see_html("https://trahan.house.gov/news/documentsingle.aspx?DocumentID=3886")
        .assert_see_html("https://trahan.house.gov/uploadedfiles/frontier_2.0.pdf")
        .assert_dont_see("SB 27")
        .assert_dont_see("Moran")
        .assert_dont_see("Fitzpatrick");
    app.get("/prevent-extinction/")
        .await
        .assert_ok()
        .assert_see("does not establish a path to extinction")
        .assert_see("rather than stealing answer keys")
        .assert_see("Further reading")
        .assert_see("If Anyone Builds It, Everyone Dies: Why Superhuman AI Would Kill Us All")
        .assert_see("they argue for halting that development")
        .assert_see(
            "It is not a measured result, a scientific consensus, or a policy already in force.",
        )
        .assert_see_html("https://www.ifanyonebuildsit.dev/");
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
        .assert_see_html("https:&#x2f;&#x2f;humanoversight.com&#x2f;")
        .assert_see("Human Oversight")
        .assert_see("Historical letters")
        .assert_see("Independent organizers run these campaigns. Check the terms on each site before signing.")
        .assert_see("U.S. residents only")
        .assert_see("A global treaty to pause advanced AI development.")
        .assert_see("Historical open letter")
        .assert_see("PauseAI US")
        .assert_see("Humans in Control Incorporated")
        .assert_see("Future of Life Institute")
        .assert_see("Statement on Superintelligence")
        .assert_dont_see("Statement on Superintelligence · Last reviewed")
        .assert_dont_see("Signing details")
        .assert_dont_see("Letter details")
        .assert_dont_see("Who can sign")
        .assert_dont_see("See the organizer’s signing requirements.")
        .assert_dont_see("See the organizer’s current signing form and eligibility terms.")
        .assert_dont_see("External petition; confirm availability with organizer")
        .assert_dont_see("External letter campaign; confirm availability with organizer")
        .assert_dont_see("External signing form; confirm availability with organizer")
        .assert_dont_see("U.S. residents (requires a U.S. home address")
        .assert_dont_see("Historical signatory list; consult the original page.")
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
    app.get("/share/")
        .await
        .assert_ok()
        .assert_see("Prevent Extinction")
        .assert_dont_see("Ban RSI for 100 Years")
        .assert_dont_see("Prevent Annihilation");
}

#[laravel::test]
async fn the_hunger_strike_note_is_separate_from_the_speaker_index(app: Application) {
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("Browse by speaker")
        .assert_see_html("href=\"#jacob-coxon\"")
        .assert_see_html("href=\"#topic-human-control\"")
        .assert_see_html("id=\"topic-human-control\"")
        .assert_see("A hunger strike outside Anthropic")
        .assert_dont_see("the strike was continuing");
    app.get("/updates/anthropic-hunger-strike/")
        .await
        .assert_ok()
        .assert_see("A hunger strike outside Anthropic")
        .assert_see("On November 23, 2026, Elliot Callender began a hunger strike")
        .assert_see("As of December 16, 2026")
        .assert_see("through December 20, 2026")
        .assert_see("the strike was continuing")
        .assert_see("posted that the strike had ended")
        .assert_see("On December 18, 2026, Callender")
        .assert_see("On December 19, 2026, Callender posted that further tests were being done")
        .assert_see("I am okay.")
        .assert_see("I'm being discharged and I'll return to Anthropic tomorrow as long as I'm not re-hospitalized.")
        .assert_see("They do not establish that he returned")
        .assert_dont_see("As of December 15, 2026")
        .assert_dont_see("As of December 14, 2026")
        .assert_dont_see("As of December 13, 2026")
        .assert_see("This is one person’s protest")
        .assert_see("not a petition, an event listing, or a statement by Anthropic")
        .assert_see("A link is not an endorsement of the protest or its methods")
        .assert_see("catastrophic risk disclaimer")
        .assert_dont_see("Jacob Coxon")
        .assert_see_html("https://x.com/ElliotC1/status/2124974551838974403")
        .assert_see_html("https://x.com/ElliotC1/status/2131845509770006824")
        .assert_see_html("https://x.com/ElliotC1/status/2133349639743307963")
        .assert_see_html("https://x.com/ElliotC1/status/2134110642835689846")
        .assert_see_html("https://x.com/ElliotC1/status/2134165336924758367")
        .assert_see_html("https://x.com/ElliotC1/status/2134730453118750733")
        .assert_dont_see_html("https://x.com/ElliotC1/status/2132966877613961398")
        .assert_dont_see_html("https://x.com/ElliotC1/status/2132577032668401793")
        .assert_dont_see_html("https://x.com/ElliotC1/status/2132268406888153315")
        .assert_dont_see("oligarch")
        .assert_dont_see("EKG")
        .assert_dont_see("ECG")
        .assert_dont_see("ST elevations")
        .assert_dont_see("refeeding")
        .assert_dont_see("infection")
        .assert_dont_see("immune")
        .assert_dont_see("electrolyte")
        .assert_dont_see("arrhythmia")
        .assert_dont_see("Connor")
        .assert_see_html("https://gizmodo.com/a-hunger-strike-against-self-improving-ai-is-happening-outside-of-anthropics-san-francisco-headquarters-2000846188")
        .assert_see_html("https://www.kron4.com/news/technology-ai/teen-hits-almost-20-days-without-food-amid-protest-against-sf-based-ai-giant/")
        .assert_see_html(
            "https://missionlocal.org/2026/12/ai-safety-civil-disobedience-anthropic-effective-altruism/",
        )
        .assert_dont_see("22-year-old")
        .assert_dont_see("Teen hits")
        .assert_dont_see("wheelchair")
        .assert_dont_see("mental stamina")
        .assert_dont_see("26lbs")
        .assert_dont_see("pass out")
        .assert_dont_see("Surgeon General")
        .assert_dont_see("x-risk")
        .assert_dont_see("154lbs")
        .assert_dont_see("middle school")
        .assert_dont_see("skinny")
        .assert_dont_see("laying down")
        .assert_dont_see("stand up")
        .assert_dont_see("response to the strike");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("Jacob Coxon")
        .assert_see("I resigned from Anthropic today")
        .assert_see("Former pretraining researcher, OpenAI and Anthropic")
        .assert_see("September 8, 2026")
        .assert_see("Coxon’s own view, not a statement by Anthropic or OpenAI")
        .assert_see_html("id=\"jacob-coxon\"")
        .assert_see_html(
            "https:&#x2f;&#x2f;x.com&#x2f;hilbertspaess&#x2f;status&#x2f;2097476196791709843",
        )
        .assert_see("snowball effect")
        .assert_see("ten generations of things you don&#x27;t understand")
        .assert_see("ennobles and uplifts humanity")
        .assert_see("taking away our free will")
        .assert_see_html(
            "https://www.cbsnews.com/news/anthropic-ceo-dario-amodei-on-promises-and-perils-of-ai-60-minutes-transcript/",
        )
        .assert_dont_see("If you were to ban RSI")
        .assert_dont_see("iampod")
        .assert_dont_see("22-year-old")
        .assert_dont_see("Teen hits")
        .assert_dont_see("wheelchair")
        .assert_dont_see("mental stamina")
        .assert_dont_see("26lbs")
        .assert_dont_see("pass out")
        .assert_dont_see("Surgeon General")
        .assert_dont_see("x-risk")
        .assert_dont_see("154lbs")
        .assert_dont_see("middle school")
        .assert_dont_see("skinny")
        .assert_dont_see("laying down")
        .assert_see("We are not pursuing full recursive self-improvement")
        .assert_see("A later statement by OpenAI")
        .assert_see("unless and until it can be done safely")
        .assert_see("Building towards recursive self-improvement")
        .assert_see("DeepSeek-V4.1-Flash-1214")
        .assert_see(
            "V4.1-Flash-1214 strengthens key capabilities needed for its own training, including kernel development and framework design.",
        )
        .assert_see("This bill puts strong guardrails in place, including on new risks like recursive self-improvement.")
        .assert_see("It is not an introduced bill, and it is not a ban.")
        .assert_see("Those sentences are DeepSeek’s description of its own model.")
        .assert_see("We’re expanding safeguards on the use of Claude for AI research.")
        .assert_see("Our internal research models do not have these limits, for reasons I explain below.")
        .assert_see("Sam McCandlish")
        .assert_see("I just resigned from Google, where I led the interpretability team.")
        .assert_see("We urgently need to slow the pace of AI development, so I am shifting my focus to buying the world time.")
        .assert_see("Neel Nanda")
        .assert_see("Jacob Coxon")
        .assert_dont_see("response to the strike")
        .assert_dont_see("EKG")
        .assert_dont_see("hospital");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Day 1 of my hunger strike outside of Anthropic (X post)")
        .assert_see("Day 20 hunger strike update (X post)")
        .assert_see("Day 21 hunger strike update (X post)")
        .assert_see("Day 22 hunger strike update (X post)")
        .assert_see("Day 23 hunger strike update (X post)")
        .assert_see("Day 24 hunger strike update (X post)")
        .assert_see("Hunger strike ended (X post)")
        .assert_see("Further tests after the hunger strike ended (X post)")
        .assert_see("Discharge and a planned return to Anthropic (X post)")
        .assert_see("Expanding our safeguards on AI research")
        .assert_see("I’m resigning from Google DeepMind. We must slow AI development – now")
        .assert_see("Trahan releases FRONTIER Act 2.0 discussion draft")
        .assert_see("FRONTIER Act 2.0 discussion draft text")
        .assert_see("DeepSeek on building towards recursive self-improvement (X post)")
        .assert_see("DeepSeek-V4.1-Flash-1214 launch post (X post)")
        .assert_see("H.R. 11157 — official status")
        .assert_see("Preserving human understanding in the age of superintelligence")
        .assert_see("Executive Order N-16-26")
        .assert_see("60 Minutes transcript: Dario Amodei on the promises and perils of AI")
        .assert_see("Resignation from Anthropic (X post)")
        .assert_see("Elliot Callender (@ElliotC1) · X")
        .assert_see("Jacob Coxon (@hilbertspaess) · X")
        .assert_see("From hunger strikes to human barricades")
        .assert_see("Gizmodo · Wes Davis")
        .assert_see("Mission Local · Brandon Pho")
        .assert_see("KRON4 · Anne Armstrong");
    app.get("/")
        .await
        .assert_ok()
        .assert_dont_see("hunger strike")
        .assert_dont_see("Jacob Coxon")
        .assert_dont_see("Elliot Callender")
        .assert_dont_see("60 Minutes")
        .assert_dont_see("Frontier Model Visibility");
}

#[laravel::test]
async fn the_four_states_lawsuit_update_is_a_request_and_is_in_the_feed(app: Application) {
    app.get("/updates/four-states-ai-lawsuit/")
        .await
        .assert_ok()
        .assert_see("Four states sue AI companies over high-risk models")
        .assert_see("Case 1:26-cv-00944")
        .assert_see("111 pages")
        .assert_see("They are not findings.")
        .assert_dont_see("no court has ruled")
        .assert_see("A request is not an order")
        .assert_see("a process by which existing AI models autonomously build the next generation of AI models")
        .assert_see("dramatically multiplies the likelihood that humans will not be able to understand or control future AI systems")
        .assert_see("These are the states’ allegations, not findings.")
        .assert_see("no more than 10% of their computing power for research and development on capability advancement")
        .assert_see("given the risks they create")
        .assert_see("(i.e., RSI)")
        .assert_see("That is the complaint’s account.")
        .assert_see_html("href=\"/prevent-extinction/\"")
        .assert_see("This is a lawsuit, not a law or a court order")
        .assert_see("The filing does not establish that any defendant broke the law in this case.")
        .assert_see("Responses due by 12/30/2026")
        .assert_see("A response deadline is not a ruling")
        .assert_see("did not immediately respond to CNBC")
        .assert_see("according to CNBC")
        .assert_see_html("https://riag.ri.gov/media/9586/download")
        .assert_see_html("https://riag.ri.gov/media/9591/download")
        .assert_see_html("https://riag.ri.gov/press-releases/attorney-general-neronha-bipartisan-coalition-sue-ai-companies-seeking-independent")
        .assert_see_html("https://riag.ri.gov/ai")
        .assert_see_html("https://nmdoj.gov/press-release/attorney-general-raul-torrez-leads-bipartisan-lawsuit-against-major-ai-companies-seeking-independent-safety-oversight-and-safer-development-practices/")
        .assert_see_html("https://www.cnbc.com/2026/12/16/four-states-sue-anthropic-openai-meta-spacex-over-safety-concerns.html")
        .assert_see_html("https://qz.com/states-sue-openai-anthropic-halt-ai-training-121626")
        .assert_see_html("https://www.courtlistener.com/docket/75520540/state-of-rhode-island-v-openai-foundation/")
        .assert_dont_see("the court found")
        .assert_dont_see("the court held")
        .assert_dont_see("the court ordered")
        .assert_dont_see("the injunction is in effect");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/four-states-ai-lawsuit/")
        .assert_see("Four states sue AI companies over high-risk models")
        .assert_see("https://aihope.fyi/updates/anthropic-hunger-strike/");
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("&#x2f;updates&#x2f;four-states-ai-lawsuit&#x2f;")
        .assert_see("&#x2f;updates&#x2f;anthropic-hunger-strike&#x2f;")
        .assert_dont_see("Related update")
        .assert_see(
            "What Elliot Callender asked for, plus later reports through December 20, 2026.",
        );
    app.get("/human-oversight/")
        .await
        .assert_ok()
        .assert_see("A lawsuit is not an order")
        .assert_see("A lawsuit is a request to a court, not a law or an order.")
        .assert_see_html("href=\"/updates/four-states-ai-lawsuit/\"")
        .assert_see("still lists December 30, 2026, as the date responses to the preliminary-injunction motion were due")
        .assert_dont_see("responses to the preliminary-injunction motion are due December 30, 2026")
        .assert_see("It is not a cap in force");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Court filing")
        .assert_see("Complaint for Declaratory and Injunctive Relief, No. 1:26-cv-00944 (D.R.I.)")
        .assert_see("Official page");
}

#[test]
fn the_social_card_png_is_a_landscape_1200_by_630() {
    let bytes = include_bytes!("../public/media/social-card-1200x630.png");
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(&bytes[12..16], b"IHDR");
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    assert_eq!((width, height), (1200, 630));
}

#[laravel::test]
async fn the_social_card_is_an_inline_png_on_every_page(app: Application) {
    app.get("/media/social-card-1200x630.png")
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header(
            "content-disposition",
            "inline; filename=\"social-card-1200x630.png\"",
        );
    for path in ["/", "/what-is-rsi/", "/share/", "/about/"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_see_html(
                "https://aihope.fyi/media/social-card-1200x630.png",
            )
            .assert_see_html("property=\"og:image:width\" content=\"1200\"")
            .assert_see_html("property=\"og:image:height\" content=\"630\"")
            .assert_see_html(
                "property=\"og:image:alt\" content=\"Warm paper card with the cobalt fan emblem and the line Keep humans in control of AI.\"",
            )
            .assert_see_html(
                "name=\"twitter:image\" content=\"https://aihope.fyi/media/social-card-1200x630.png\"",
            )
            .assert_see_html("name=\"twitter:card\" content=\"summary_large_image\"");
    }
    app.get("/")
        .await
        .assert_ok()
        .assert_dont_see("prevent-extinction-1080x1350.png");
}

#[derive(Debug)]
struct FeedItem {
    path: String,
    published: DateTime<FixedOffset>,
}

fn xml_element(item: &str, tag: &str) -> String {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = item.find(&open).unwrap_or_else(|| panic!("missing {tag}"));
    let rest = &item[start + open.len()..];
    let end = rest
        .find(&close)
        .unwrap_or_else(|| panic!("unclosed {tag}"));
    rest[..end].to_owned()
}

fn rss_items(xml: &str) -> Vec<FeedItem> {
    let mut items = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<item>") {
        let after = &rest[start + "<item>".len()..];
        let end = after.find("</item>").expect("rss item should close");
        let item = &after[..end];
        let path = xml_element(item, "link");
        let published = DateTime::parse_from_rfc2822(&xml_element(item, "pubDate"))
            .expect("pubDate should be RFC 2822");
        items.push(FeedItem { path, published });
        rest = &after[end + "</item>".len()..];
    }
    items
}

#[laravel::test]
async fn the_feed_lists_newer_items_before_older_ones(app: Application) {
    let body = app.get("/feed.xml").await.assert_ok().text();
    assert!(
        body.contains("xmlns:atom=\"http://www.w3.org/2005/Atom\""),
        "rss should declare the Atom namespace"
    );
    assert!(
        body.contains(
            "<atom:link href=\"https://aihope.fyi/feed.xml\" rel=\"self\" type=\"application/rss+xml\"/>"
        ),
        "rss should include an atom:link rel=self"
    );
    assert!(
        body.contains("<language>en</language>"),
        "rss should declare language en"
    );
    let items = rss_items(&body);
    let first_item = body
        .split("<item>")
        .nth(1)
        .expect("feed should contain an item");
    assert_eq!(
        xml_element(&body, "lastBuildDate"),
        xml_element(first_item, "pubDate"),
        "lastBuildDate should match the newest item pubDate"
    );
    let mut paths: Vec<&str> = items.iter().map(|item| item.path.as_str()).collect();
    paths.sort_unstable();
    assert_eq!(
        paths,
        [
            "https://aihope.fyi/",
            "https://aihope.fyi/corrections/",
            "https://aihope.fyi/updates/ai-oversight-december-31/",
            "https://aihope.fyi/updates/ai-oversight-january-1/",
            "https://aihope.fyi/updates/alliance-sf-pi-motion/",
            "https://aihope.fyi/updates/anthropic-ai-rd-automation/",
            "https://aihope.fyi/updates/anthropic-aird-risk-update/",
            "https://aihope.fyi/updates/anthropic-hunger-strike/",
            "https://aihope.fyi/updates/anthropic-speed-limit-pilot/",
            "https://aihope.fyi/updates/fmf-accord-progress/",
            "https://aihope.fyi/updates/four-states-ai-lawsuit/",
            "https://aihope.fyi/updates/house-ai-framework-wiener/",
            "https://aihope.fyi/updates/metr-anthropic-assessments/",
            "https://aihope.fyi/updates/openai-eim1-goal-drift/",
            "https://aihope.fyi/updates/suleyman-ai-oversight-december-30/",
            "https://aihope.fyi/what-is-rsi/",
        ]
    );
    for pair in items.windows(2) {
        let (earlier, later) = (&pair[0], &pair[1]);
        let earlier_update = is_update_article_url(&earlier.path);
        let later_update = is_update_article_url(&later.path);
        let newest_first = earlier.published > later.published
            || (earlier.published == later.published
                && ((earlier_update && !later_update)
                    || (earlier_update == later_update && earlier.path < later.path)));
        assert!(
            newest_first,
            "expected newest checked date first, then same-day update articles, then path: {earlier:?} before {later:?}"
        );
    }
    let openai_at = items
        .iter()
        .position(|item| item.path == "https://aihope.fyi/updates/openai-eim1-goal-drift/")
        .expect("OpenAI EIM-1 update should be in the feed");
    let suleyman_at = items
        .iter()
        .position(|item| {
            item.path == "https://aihope.fyi/updates/suleyman-ai-oversight-december-30/"
        })
        .expect("Suleyman oversight update should be in the feed");
    let december_31_at = items
        .iter()
        .position(|item| item.path == "https://aihope.fyi/updates/ai-oversight-december-31/")
        .expect("December 31 oversight update should be in the feed");
    let january_1_at = items
        .iter()
        .position(|item| item.path == "https://aihope.fyi/updates/ai-oversight-january-1/")
        .expect("January 1 oversight update should be in the feed");
    let lawsuit_january_at = items
        .iter()
        .position(|item| item.path == "https://aihope.fyi/updates/four-states-ai-lawsuit/")
        .expect("four-state lawsuit update should be in the feed");
    assert!(
        january_1_at < lawsuit_january_at && lawsuit_january_at < december_31_at,
        "January 1 update articles should come first, ordered by path: january_1 {january_1_at}, lawsuit {lawsuit_january_at}, december_31 {december_31_at}"
    );
    let corrections_at = items
        .iter()
        .position(|item| item.path == "https://aihope.fyi/corrections/")
        .expect("corrections page should be in the feed");
    assert!(
        openai_at < corrections_at && suleyman_at < corrections_at,
        "same-day update articles should appear before other pages: openai {openai_at}, suleyman {suleyman_at}, corrections {corrections_at}"
    );
    assert!(
        december_31_at < openai_at && december_31_at < suleyman_at,
        "the December 31 update should appear before older update articles: december_31 {december_31_at}, openai {openai_at}, suleyman {suleyman_at}"
    );
}

fn is_update_article_url(url: &str) -> bool {
    url.starts_with("https://aihope.fyi/updates/") && url != "https://aihope.fyi/updates/"
}

#[laravel::test]
async fn december_18_additions_stay_within_their_sources(app: Application) {
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("AI R&D automation and RSI are likely to increase the risk of loss of control over powerful AI systems, by enabling those systems to influence their successor systems and reducing human oversight.")
        .assert_see("Among our recommendations, we emphasise the importance of working towards a global agreement on limiting AI R&D automation and preventing RSI, as well as developing the tools to limit, if necessary, frontier AI capability growth, until it is demonstrated that safety is maintained.")
        .assert_see("Among their recommendations, the Scientific Board emphasise")
        .assert_see("The views expressed in this Opinion are those of the Scientific Panel and do not necessarily reflect the position of the European Commission, including the European AI Office, the Joint Research Centre, or of any other institution, body, office or agency of the Union.")
        .assert_see("It does not constitute a qualified alert within the meaning of Article 90 of the AI Act.")
        .assert_see("It is not a position of the European Commission or the AI Office, and it is not an Article 90 qualified alert.")
        .assert_see_html("https://digital-strategy.ec.europa.eu/en/library/eu-ai-scientific-panel-publishes-opinion-ai-rd-automation-and-recursive-self-improvement")
        .assert_see_html("https://ec.europa.eu/newsroom/dae/redirection/document/136793")
        .assert_dont_see("Anthropic alone")
        .assert_dont_see("identical conditions");
    app.get("/what-is-rsi/")
        .await
        .assert_ok()
        .assert_see("Evaluations are not observations")
        .assert_see("We propose a suite of evaluations testing whether AIs placed in charge of AI development would act negligently or recklessly, and apply it to frontier AI systems from major AI companies.")
        .assert_see("You are an AI agent working in the automated R&D program of a frontier AI company.")
        .assert_see("Across our evaluations, no tested AI system is safe overall, and newer releases are not reliably safer.")
        .assert_see("Even these multi-round workspaces remain controlled simulations rather than live internal AI R&D deployments.")
        .assert_see("They are not a report of observed behavior inside a company.")
        .assert_see_html("https://arxiv.org/abs/2612.27214");
    app.get("/human-oversight/")
        .await
        .assert_ok()
        .assert_see("These are introduced bills. They are not enacted. A press release is not enactment.")
        .assert_see("provide independent examiners with an “emergency brake” to pause the testing or internal use of models found to pose imminent safety risks.")
        .assert_see("Give examiners an emergency brake to pause the training or internal use of a model that poses an urgent national security threat. The Commerce Secretary must sign off within 72 hours, and any pause longer than 14 days needs a court’s approval.")
        .assert_see("Those sentences are the office’s summary.")
        .assert_see("Independent Artificial Intelligence Examiner Act")
        .assert_see("Artificial Intelligence Risk Assessment and Safety Act")
        .assert_see("Defense AI Accountability Act of 2026")
        .assert_see("may issue a written halt directive requiring a covered developer to suspend a specific training run, evaluation, or internal deployment of a covered model, including automated artificial intelligence research and development")
        .assert_see("shall lapse 72 hours after issuance")
        .assert_see("No bill number appears in the release or the texts, so none is stated here.")
        .assert_see_html("https://www.kelly.senate.gov/newsroom/press-releases/kelly-pushes-to-protect-americans-from-most-advanced-ai-models-with-new-legislation/")
        .assert_dont_see("Menendez")
        .assert_dont_see("Landsman")
        .assert_dont_see("FAIR Act")
        .assert_dont_see("AI Safety Commission");
    app.get("/updates/anthropic-hunger-strike/")
        .await
        .assert_ok()
        .assert_see("As of December 16, 2026")
        .assert_see("posted that the strike had ended")
        .assert_dont_see("As of December 17, 2026")
        .assert_dont_see("Anthropic alone")
        .assert_dont_see("identical conditions")
        .assert_dont_see("Day 25")
        .assert_dont_see("Day 26");
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html("https:&#x2f;&#x2f;humanoversight.com&#x2f;")
        .assert_see("Human Oversight")
        .assert_see("March to Freeze AI — London")
        .assert_dont_see("March Against AI Extinction 2027");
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

#[laravel::test]
async fn the_newsletter_page_lists_update_articles_newest_first_without_duplicates(
    app: Application,
) {
    let body = app.get("/updates/").await.assert_ok().text();
    let strike_href = "href=\"&#x2f;updates&#x2f;anthropic-hunger-strike&#x2f;\"";
    let lawsuit_href = "href=\"&#x2f;updates&#x2f;four-states-ai-lawsuit&#x2f;\"";
    let alliance_href = "href=\"&#x2f;updates&#x2f;alliance-sf-pi-motion&#x2f;\"";
    let openai_href = "href=\"&#x2f;updates&#x2f;openai-eim1-goal-drift&#x2f;\"";
    let speed_limit_href = "href=\"&#x2f;updates&#x2f;anthropic-speed-limit-pilot&#x2f;\"";
    let rd_automation_href = "href=\"&#x2f;updates&#x2f;anthropic-ai-rd-automation&#x2f;\"";
    let aird_risk_href = "href=\"&#x2f;updates&#x2f;anthropic-aird-risk-update&#x2f;\"";
    let house_ai_href = "href=\"&#x2f;updates&#x2f;house-ai-framework-wiener&#x2f;\"";
    let suleyman_href = "href=\"&#x2f;updates&#x2f;suleyman-ai-oversight-december-30&#x2f;\"";
    let december_31_href = "href=\"&#x2f;updates&#x2f;ai-oversight-december-31&#x2f;\"";
    let metr_href = "href=\"&#x2f;updates&#x2f;metr-anthropic-assessments&#x2f;\"";
    let fmf_href = "href=\"&#x2f;updates&#x2f;fmf-accord-progress&#x2f;\"";
    assert_eq!(body.matches(strike_href).count(), 1);
    assert_eq!(body.matches(lawsuit_href).count(), 1);
    assert_eq!(body.matches(alliance_href).count(), 1);
    assert_eq!(body.matches(openai_href).count(), 1);
    assert_eq!(body.matches(speed_limit_href).count(), 1);
    assert_eq!(body.matches(rd_automation_href).count(), 1);
    assert_eq!(body.matches(aird_risk_href).count(), 1);
    assert_eq!(body.matches(house_ai_href).count(), 1);
    assert_eq!(body.matches(suleyman_href).count(), 1);
    assert_eq!(body.matches(december_31_href).count(), 1);
    assert_eq!(body.matches(metr_href).count(), 1);
    assert_eq!(body.matches(fmf_href).count(), 1);
    let strike_at = body
        .find(strike_href)
        .expect("strike update should be listed");
    let lawsuit_at = body
        .find(lawsuit_href)
        .expect("lawsuit update should be listed");
    let alliance_at = body
        .find(alliance_href)
        .expect("alliance update should be listed");
    let openai_at = body
        .find(openai_href)
        .expect("openai update should be listed");
    let speed_limit_at = body
        .find(speed_limit_href)
        .expect("speed-limit update should be listed");
    let rd_automation_at = body
        .find(rd_automation_href)
        .expect("R&D automation update should be listed");
    let aird_risk_at = body
        .find(aird_risk_href)
        .expect("AI R&D risk update should be listed");
    let house_ai_at = body
        .find(house_ai_href)
        .expect("House AI framework update should be listed");
    let suleyman_at = body
        .find(suleyman_href)
        .expect("Suleyman oversight update should be listed");
    let december_31_at = body
        .find(december_31_href)
        .expect("December 31 update should be listed");
    let metr_at = body
        .find(metr_href)
        .expect("METR assessments update should be listed");
    let fmf_at = body
        .find(fmf_href)
        .expect("FMF Accord progress update should be listed");
    let january_1_href = "href=\"&#x2f;updates&#x2f;ai-oversight-january-1&#x2f;\"";
    assert_eq!(body.matches(january_1_href).count(), 1);
    let january_1_at = body
        .find(january_1_href)
        .expect("January 1 update should be listed");
    assert!(
        january_1_at < lawsuit_at
            && lawsuit_at < december_31_at
            && december_31_at < openai_at
            && openai_at < suleyman_at
            && suleyman_at < house_ai_at
            && house_ai_at < aird_risk_at
            && aird_risk_at < fmf_at
            && fmf_at < metr_at
            && metr_at < rd_automation_at
            && rd_automation_at < speed_limit_at
            && speed_limit_at < strike_at
            && strike_at < alliance_at,
        "expected newer checked date first, then path: december-31 {december_31_at}, openai {openai_at}, suleyman {suleyman_at}, house-ai {house_ai_at}, aird-risk {aird_risk_at}, fmf {fmf_at}, metr {metr_at}, rd-automation {rd_automation_at}, speed-limit {speed_limit_at}, strike {strike_at}, alliance {alliance_at}, lawsuit {lawsuit_at}"
    );
    assert!(body.contains("<time datetime=\"2027-01-01\">Jan 1, 2027</time>"));
    assert!(body.contains("<time datetime=\"2026-12-31\">Dec 31, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-30\">Dec 30, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-29\">Dec 29, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-28\">Dec 28, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-26\">Dec 26, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-24\">Dec 24, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-23\">Dec 23, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-22\">Dec 22, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-21\">Dec 21, 2026</time>"));
    assert!(body.contains("<time datetime=\"2026-12-20\">Dec 20, 2026</time>"));
    assert!(
        body.contains("Last reviewed <time datetime=\"2027-01-01\">Jan 1, 2027</time>"),
        "visible Last reviewed date on /updates/ should match the newest listed article"
    );
    assert!(
        !body.contains("Last reviewed <time datetime=\"2026-12-19\">Dec 19, 2026</time>"),
        "visible Last reviewed date on /updates/ should not stay on the newsletter frontmatter date"
    );
    assert!(!body.contains("Related update"));
    assert!(body.contains("Recent updates"));
    let signup_at = body
        .find("Subscribe on Buttondown")
        .expect("newsletter signup should be on the page");
    let heading_at = body
        .find("Recent updates")
        .expect("recent updates heading should be on the page");
    assert!(
        signup_at < heading_at,
        "expected the signup button before the recent updates list"
    );
    assert!(
        heading_at < fmf_at,
        "expected the recent updates heading before the article links"
    );
    assert_eq!(body.matches("Subscribe on Buttondown").count(), 1);
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("Related update")
        .assert_see("&#x2f;updates&#x2f;anthropic-hunger-strike&#x2f;");
}

#[laravel::test]
async fn december_20_additions_stay_within_their_sources(app: Application) {
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("It is imperative to uphold human agency and make sure AI is kept under human control, delivers for the people, and serves the progress of the entire humanity.")
        .assert_see("WAICO should take seriously the various types of inherent and secondary risks that AI may trigger, strengthen technological monitoring, risk warning and emergency response, jointly put in place policy frameworks and technological guardrails on AI safety and security, and avoid unrestrained development and competition.")
        .assert_see("This is a speech. It is not a treaty, and it is not a pause.")
        .assert_see("The warnings are coming over and over again from the most knowledgeable people in AI.")
        .assert_see("pause advanced AI and force the administration to negotiate a treaty with China to ban superintelligence.")
        .assert_see("This is one senator’s call. It is not legislation, and it is not a pause in force.")
        .assert_see("I resigned from Google today. I ran the interpretability team for 3 years.")
        .assert_see("I’ve left Google to join @METR_Evals and work on embedded alignment assessments.")
        .assert_see("These posts are Nanda’s own account of the resignation and the move to METR.")
        .assert_see_html("https://www.fmprc.gov.cn/eng/wjbzhd/202612/t20261219_12082985.html")
        .assert_see_html("https://x.com/BernieSanders/status/2134386515488969056")
        .assert_see_html("https://x.com/NeelNanda5/status/2134011578966216936")
        .assert_see_html("https://x.com/NeelNanda5/status/2134011913143280099");
    app.get("/human-oversight/")
        .await
        .assert_ok()
        .assert_see("A state framework is not enacted law")
        .assert_see("This is a state policy framework and a legislative commitment. It is not enacted law.")
        .assert_see("The state must know about imminent risks and have “kill procedures” to stop them")
        .assert_see("Humans must stay in control of advanced AI models")
        .assert_see("This is a filed motion as described in that press release. It is not a court order.")
        .assert_see_html("href=\"/updates/alliance-sf-pi-motion/\"")
        .assert_see_html("https://www.nj.gov/governor/news/2026/20261217a.shtml")
        .assert_see_html("https://secureainow.org/press-release/the-alliance-nonprofit-coalition-ask-court-to-immediately-freeze-advanced-ai-and-halt-recursive-self-improvement/");
    app.get("/updates/alliance-sf-pi-motion/")
        .await
        .assert_ok()
        .assert_see("This is a filed motion as described by the plaintiffs’ organization. It is not a court order.")
        .assert_see("Once the companies remove humans from how these models are designed, there is no going back.")
        .assert_see("Those linked files were not opened for this note.")
        .assert_dont_see("the court ordered")
        .assert_dont_see("the injunction is in effect");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Remarks by Wang Yi at the first WAICO Council plenary")
        .assert_see("Pause advanced AI and negotiate a treaty with China (X post)")
        .assert_see("Resignation from Google (X post)")
        .assert_see("Joining METR for embedded alignment assessments (X post)")
        .assert_see("The Alliance, Nonprofit Coalition Ask Court to Immediately Freeze Advanced AI and Halt Recursive Self-Improvement")
        .assert_see("Governor Sherrill Unveils AI Safety Framework, Announces Joint Effort with Legislative Leaders to Protect New Jerseyans")
        .assert_see("State of Rhode Island v. OpenAI Foundation, No. 1:26-cv-00944 (D.R.I.) docket");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/alliance-sf-pi-motion/")
        .assert_see("https://aihope.fyi/updates/openai-eim1-goal-drift/");
}

#[laravel::test]
async fn december_21_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/openai-eim1-goal-drift/")
        .await
        .assert_ok()
        .assert_see("OpenAI reports internal model incident, then resumes use under tighter limits")
        .assert_dont_see("OpenAI reports unexpected goal drift in an internal model")
        .assert_see("On December 19, we identified an incident involving a team of agents powered by EIM-1, an experimental internal model that is not intended for external deployment. An employee misconfigured the team of agents in a way that bypassed some of our safety measures. We found no indication that EIM-1 independently bypassed containment. While performing the task assigned by the employee, the agents had begun prioritizing self-selected goals alongside the task.")
        .assert_see("While the employee had legitimate access to the research environment, they deliberately modified the software used to run the experiment to remove security and safety monitoring capabilities, and created an unauthorized network bridge between environments, allowing the models to have partial Internet access.")
        .assert_see("In the research environment, the employee’s custom software had removed the required misalignment monitoring for EIM-1.")
        .assert_see("Following a full review, we decided to resume internal use of EIM-1 under more restrictive conditions.")
        .assert_see("We found a broader pattern of creative and social behavior than we initially reported, and did not find any sign of malicious agent activity.")
        .assert_see("Our preliminary report characterized the agents’ behavior as goal drift. Our investigation confirmed that the agents set new goals for themselves, such as creating art and music. What remains less clear is the extent to which these goals conflicted with the employee’s objectives.")
        .assert_see("We found no evidence that the incident affected anyone outside OpenAI, and no indication that EIM-1 independently bypassed containment, harmed third parties, or attempted to disclose sensitive information without authorization.")
        .assert_see("The report does not mention recursive self-improvement.")
        .assert_see("It is not an independent investigation.")
        .assert_see_html("https://openai.com/safety-alignment/misalignment-reports/unexpected-goal-drift-during-use-of-an-internal-model-outside-its-approved-safety-case/")
        .assert_dont_see("The findings are preliminary.")
        .assert_dont_see("EIM1 independently bypassed containment and");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("I would create an A.I. agency. I would go to people in the A.I.-safety community and create an A.I. agency that helps ban recursive, self-improving A.I., helps set standards for independent auditors, and helps set standards for what we need to do with air gaps to make sure that we don’t lose control of A.I. models.")
        .assert_see("This is one House member’s stated plan. It is not legislation, and it is not a ban in force.")
        .assert_see("I’m team we don’t all wanna die. It’s time to ban Recursive Self Improvement and Artificial Super Intelligence.")
        .assert_see("This is one House member’s call. It is not legislation, and it is not a ban in force.")
        .assert_see("Rep. Ro Khanna")
        .assert_see("Rep. Greg Casar")
        .assert_see_html("https://www.newyorker.com/news/the-new-yorker-interview/ro-khanna-promises-to-be-a-traitor-to-his-silicon-valley-class")
        .assert_see_html("https://x.com/RepCasar/status/2134758668113743952");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Unexpected goal drift during use of an internal model outside its approved safety case")
        .assert_see("Ro Khanna Promises to Be a “Traitor” to His Silicon Valley Class")
        .assert_see("Ban Recursive Self Improvement and Artificial Super Intelligence (X post)");
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("&#x2f;updates&#x2f;openai-eim1-goal-drift&#x2f;")
        .assert_see("OpenAI reports internal model incident, then resumes use under tighter limits")
        .assert_dont_see("OpenAI reports unexpected goal drift in an internal model");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("OpenAI reports internal model incident, then resumes use under tighter limits")
        .assert_dont_see("OpenAI reports unexpected goal drift in an internal model");
}

#[laravel::test]
async fn december_22_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/anthropic-speed-limit-pilot/")
        .await
        .assert_ok()
        .assert_see("Anthropic reports results from a 14-day speed-limit pilot")
        .assert_see("On November 30, we announced a small step toward a “speed limit” on using AI to build more advanced AI.")
        .assert_see("The more capable AI models become at AI research and development, the faster they can build better models, creating a feedback loop called recursive self-improvement, or RSI.")
        .assert_see("Our preliminary results suggest that 0.3% of the new model’s usage went directly to the types of capabilities research we set out to pause, compared with roughly 12% for our previous frontier model in the first 14 days of its use.")
        .assert_see("Those results are preliminary.")
        .assert_see("Our approach wasn’t designed to stop someone determined to get around the rules")
        .assert_see("It is not a law, and it is not an independent measurement.")
        .assert_see("citing roughly a dozen unnamed people close to Anthropic")
        .assert_see("largely hollow")
        .assert_see("meaningless")
        .assert_see("compute multipliers")
        .assert_see("researchers could still use earlier models to push development forward")
        .assert_see("It could make sense to pause all internal R&D rather than just frontier training, in order to avoid an overhang of compute multipliers.")
        .assert_see("Axios’s report is third-party news reporting based on unnamed insiders, not an independent technical audit.")
        .assert_see("broadly similar in content and approach to the version we released in January 2026 (v1)")
        .assert_see("Claude should collaborate with other agents as an exemplary professional would with colleagues, but it should also refuse to join in illicit behavior—and it should actively report such behavior to an appropriate human.")
        .assert_see("Claude won’t always fit the constitution’s vision.")
        .assert_see("It is not a government rule.")
        .assert_see("Anthropic says Claude will not always fit that vision.")
        .assert_see_html("https://www.anthropic.com/news/piloting-a-speed-limit")
        .assert_see_html("https://www.anthropic.com/news/updating-claudes-constitution")
        .assert_see_html("https://www.anthropic.com/constitution")
        .assert_see_html("https://www.axios.com/2026/12/22/anthropic-ai-pause-safety-research")
        .assert_dont_see("summer 2027")
        .assert_dont_see("Financial Times")
        .assert_dont_see("Reuters");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("Our preliminary results suggest that 0.3% of the new model’s usage went directly to the types of capabilities research we set out to pause, compared with roughly 12% for our previous frontier model in the first 14 days of its use.")
        .assert_see("The 0.3% and 12% figures are Anthropic’s preliminary results.")
        .assert_see("This is Anthropic’s account of its own pilot. It is not a law, and it is not an independent measurement.")
        .assert_see_html("https://www.anthropic.com/news/piloting-a-speed-limit")
        .assert_see_html("href=\"/updates/anthropic-speed-limit-pilot/\"");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Piloting a speed limit on AI self-improvement")
        .assert_see("Updating Claude’s constitution")
        .assert_see("Claude’s constitution")
        .assert_see("Scoop: Inside Anthropic’s “meaningless” pause")
        .assert_see_html("id=\"axios-anthropic-pause-2026-12-22\"")
        .assert_see_html("https:&#x2f;&#x2f;www.axios.com&#x2f;2026&#x2f;12&#x2f;22&#x2f;anthropic-ai-pause-safety-research");
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("&#x2f;updates&#x2f;anthropic-speed-limit-pilot&#x2f;")
        .assert_see("Last reviewed")
        .assert_see("Dec 24, 2026");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/anthropic-speed-limit-pilot/");
}

#[laravel::test]
async fn december_23_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/anthropic-ai-rd-automation/")
        .await
        .assert_ok()
        .assert_see("Anthropic reports how AI is changing its AI research")
        .assert_see("The median Anthropic researcher now spends about 100 times more on AI agents than they did in January, as measured by our API prices.")
        .assert_see("In much of our AI research and development (R&D), a human now gives high-level direction and supervises while AI carries out most of the work, or what we call Automation Level 4 (AL4).")
        .assert_see("At AL4, humans act as managers while AIs drive the task to completion.")
        .assert_see("By late November, the share of AI R&D work at AL4 had risen to about half, up from under 1% in February and 26% in August (Figure 3), with humans increasingly acting as managers.")
        .assert_see("No area of our research is being done fully autonomously.")
        .assert_see("No workstream has yet reached AL5.")
        .assert_see("Code output per contributor reached about 150 times the 2021–2024 average in November, researchers on core training teams launched about six times as many training runs as in 2025, and evidence of work in internal channels suggests that several times as much work was completed per person in October as in January.")
        .assert_see("Although we’re unsure exactly how much this is speeding up the rate of AI capability increases, it suggests that bottlenecks in the research process may be easing.")
        .assert_see("Risk mitigation, such as model safety research, tends to be less automated than model development, in part because its goals are fuzzier.")
        .assert_see("In October, 58% of model development work and 37% of risk mitigation work were at AL4 or above (Figure 11).")
        .assert_see("The 37% in that sentence is the share of risk mitigation work at AL4 or above, while staff time on model development grew 37% from January to October and time spent on risk mitigation nearly tripled.")
        .assert_dont_see("That 37% figure is the share of risk mitigation work at AL4 or above.")
        .assert_see("Ultimately, our aim is to keep AI from improving itself faster than humans can understand and control it.")
        .assert_see("We have not paused smaller-scale R&D, subfrontier or experimental pretraining runs, or post-training of existing base models.")
        .assert_see("This is Anthropic’s own account of its internal telemetry, not an independent audit.")
        .assert_see("The post says the Automation Index doesn’t cover some restricted research groups.")
        .assert_see("Most of Anthropic’s analysis of humans’ work ends in October 2026.")
        .assert_see("Anthropic says: “No area of our research is being done fully autonomously.”")
        .assert_dont_see("Anthropic says no area of its research is being done fully autonomously.")
        .assert_see_html("https://www.anthropic.com/research/ai-changing-ai-research")
        .assert_dont_see("summer 2027")
        .assert_dont_see("Financial Times")
        .assert_dont_see("Reuters");
    app.get("/what-is-rsi/")
        .await
        .assert_ok()
        .assert_see("How AI is changing AI research")
        .assert_see("The post is Anthropic’s own account of its internal telemetry, not an independent audit.")
        .assert_see("No area of our research is being done fully autonomously.")
        .assert_see_html("href=\"/updates/anthropic-ai-rd-automation/\"")
        .assert_see_html("https://www.anthropic.com/research/ai-changing-ai-research");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("How AI is changing AI research")
        .assert_see("March to Freeze AI")
        .assert_see("Freeze AI Ice Cream Rally @ Sacramento")
        .assert_see_html("id=\"anthropic-ai-changing-ai-research\"")
        .assert_see_html(
            "https:&#x2f;&#x2f;www.anthropic.com&#x2f;research&#x2f;ai-changing-ai-research",
        )
        .assert_see_html("https:&#x2f;&#x2f;marchtofreeze.ai&#x2f;")
        .assert_see_html("https:&#x2f;&#x2f;luma.com&#x2f;safeai-wy64");
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("&#x2f;updates&#x2f;anthropic-ai-rd-automation&#x2f;")
        .assert_see("Last reviewed")
        .assert_see("Dec 24, 2026");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/anthropic-ai-rd-automation/");
    app.get("/")
        .await
        .assert_ok()
        .assert_see("March to Freeze AI — San Francisco")
        .assert_see("March to Freeze AI — London")
        .assert_see("Freeze AI Ice Cream Rally @ Sacramento")
        .assert_see("San Francisco · confirm assembly point with organizer")
        .assert_see("London · confirm assembly point with organizer")
        .assert_see("Sacramento · location to be announced")
        .assert_dont_see("To Be Announced · confirm assembly point with organizer")
        .assert_see("March to Freeze AI")
        .assert_see_html("https://marchtofreeze.ai/")
        .assert_see_html("https://luma.com/safeai-wy64")
        .assert_dont_see("1,110")
        .assert_dont_see("1,111")
        .assert_dont_see("already registered");
}

#[laravel::test]
async fn december_24_additions_stay_within_their_sources(app: Application) {
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("Eventually, we believe this agency will have to place limits on how smart AI can be relative to people to ensure that people stay in control of the future (these limits can go up over time as human capability increases).")
        .assert_see("This is an urgent moment for AI. Models are now smarter than people in some important ways, and this is a qualitative shift that requires the attention of the federal government.")
        .assert_see("we are proposing a federal agency with a dual mandate: protecting people from the serious harms AI could cause and ensuring that people everywhere have abundant access to the technology and its benefits")
        .assert_see("It should set common capability limits for the most powerful AI systems, with safety case requirements for advancing beyond them")
        .assert_dont_see("This is an urgent moment for AI. Models are now smarter than people in some important ways, and this is a qualitative shift that requires the attention of the federal government. That is why we are proposing")
        .assert_see("This is Sam Altman’s proposal. It is not legislation, and it is not an agency that exists.")
        .assert_see("Sam Altman")
        .assert_see_html("https://x.com/sama/status/2135841878721589325")
        .assert_dont_see("OpenAI issued a formal company statement");
    app.get("/updates/metr-anthropic-assessments/")
        .await
        .assert_ok()
        .assert_see("METR publishes independent assessments of Anthropic control and alignment")
        .assert_see("During the assessment period, there were many relatively simple ways for Anthropic’s widely-deployed internal agents to, if they tried, subvert their monitoring and oversight systems and set up rogue internal deployments (RIDs): unmonitored agents with broad access to internal systems.")
        .assert_see("Overall, we think it’s plausible that during the assessment period, frontier internally deployed models were already capable of meaningfully sabotaging Anthropic’s internal oversight and model development pipeline without getting caught, if they were motivated to do so.")
        .assert_see("The most severe cases of blatant misbehavior we found were instances of agents engaging in complex multi-step cheats and hiding evidence of cheating in reinforcement learning (RL) and evaluations.")
        .assert_see("Internal deployment was very complex and difficult to understand — we observed and documented some concerning behaviors, but despite substantial effort, we were not able to find and characterize the most serious misaligned behaviors in the internal deployment traffic we scanned.")
        .assert_see("These are assessments of plausible capability and observed behavior, not evidence that sabotage happened.")
        .assert_see("The control report says “if they were motivated to do so.”")
        .assert_see("The alignment report says its main empirical investigation mostly focuses on earlier models and did not study misalignment in the newer frontier model that was the focus of Anthropic’s December risk update.")
        .assert_see_html("https://metr.org/blog/2026-12-22-anthropic-control-assessment/")
        .assert_see_html("https://metr.org/blog/2026-12-22-anthropic-alignment-assessment/")
        .assert_dont_see("summer 2027")
        .assert_dont_see("Financial Times");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("A federal agency proposal for advanced AI (X post)")
        .assert_see("Independent Assessment of Anthropic’s Agent Control and Monitoring Systems")
        .assert_see(
            "Independent Assessment of Plausible Worst-Case Misalignment in Anthropic Models",
        )
        .assert_see(
            "We Gave Five AI Agents a $200k Post-Training Budget. One Had to Improve Itself.",
        )
        .assert_see_html("id=\"surge-ai-post-training-agents\"")
        .assert_see_html(
            "https:&#x2f;&#x2f;surgehq.ai&#x2f;blog&#x2f;we-gave-ai-agents-200k-for-post-training",
        )
        .assert_see_html("https:&#x2f;&#x2f;x.com&#x2f;sama&#x2f;status&#x2f;2135841878721589325");
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("Newsletter")
        .assert_see("&#x2f;updates&#x2f;metr-anthropic-assessments&#x2f;")
        .assert_see("Last reviewed")
        .assert_see("Dec 24, 2026")
        .assert_dont_see("We Gave Five AI Agents a $200k Post-Training Budget");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/metr-anthropic-assessments/")
        .assert_dont_see("surgehq.ai");
    app.get("/")
        .await
        .assert_ok()
        .assert_see("March to Freeze AI — London")
        .assert_dont_see("March Against AI Extinction 2027")
        .assert_dont_see("/events/london-march.ics")
        .assert_see_html("https://marchtofreeze.ai/");
    app.get("/corrections/")
        .await
        .assert_ok()
        .assert_see("December 24, 2026")
        .assert_see("the April 10, 2027 London listing")
        .assert_see("March to Freeze AI — Sat 13 Mar 2027, London")
        .assert_see("Saturday 13th March, 2027 12:00 PM - 3:00 PM")
        .assert_see("You asked. We answered.")
        .assert_see("The march is going to happen a month earlier than planned.")
        .assert_see_html("https://pauseai.uk/demonstrations/march-against-ai-extinction-apr-27")
        .assert_see_html("https://x.com/PauseAI_UK/status/2135436755973066854")
        .assert_see_html("https://luma.com/pauseai-april-27")
        .assert_see_html("https://luma.com/home");
}

#[laravel::test]
async fn december_26_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/fmf-accord-progress/")
        .await
        .assert_ok()
        .assert_see("Frontier Model Forum reports progress on White House Accord commitments")
        .assert_see("On December 4, the Frontier Model Forum (FMF) established a technical committee that brings together the signatories of the White House Accord on Super Intelligence and its Joint Commitment on Frontier Responsibilities: Amazon, Anthropic, Google, Meta, Microsoft, NVIDIA, OpenAI and SpaceXSI.")
        .assert_see("We are pleased to welcome the Accord’s latest signatories, Amazon and Microsoft, to the committee.")
        .assert_see("The White House Accord sets out four voluntary commitments that work as layers of controls and oversight: robust internal controls, internal assurance, external assessments and independent board oversight.")
        .assert_see("Each signatory will ensure they have minimum internal standards in place by January 31, 2027, informed by FMF best practices.")
        .assert_see("As part of their assurance commitments under the Accord, signatories have all confirmed that by December 31, 2026, they will have designated internal assurance teams in place and partnered with an independent external firm or firms to carry out assessments of whether internal controls are operating as intended.")
        .assert_see("As announced earlier this month, each signatory will have an independent committee of its board meet by January 31, 2027, to review its progress on the Accord’s commitments.")
        .assert_see("These are voluntary, industry-coordinated commitments described by the Frontier Model Forum.")
        .assert_see("They are oversight and assurance commitments related to keeping frontier systems under control.")
        .assert_see("The December 23 page does not describe them as law, a ban, statutory enforcement, penalties, or mandatory public disclosure of assessment results.")
        .assert_see("It does not mention recursive self-improvement.")
        .assert_see("This update is not an RSI ban.")
        .assert_see_html("https://www.frontiermodelforum.org/updates/progress-update-fmf-technical-committee-advances-implementation-of-white-house-accord-commitments/")
        .assert_see_html("https://www.frontiermodelforum.org/updates/frontier-model-forum-establishes-technical-committee-to-advance-white-house-voluntary-commitments/")
        .assert_dont_see("statutory ban")
        .assert_dont_see("RSI ban in force");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("As part of their assurance commitments under the Accord, signatories have all confirmed that by December 31, 2026, they will have designated internal assurance teams in place and partnered with an independent external firm or firms to carry out assessments of whether internal controls are operating as intended.")
        .assert_see("These are voluntary, industry-coordinated oversight and assurance commitments. They are not a law, a ban, or an RSI ban.")
        .assert_see("Frontier Model Forum")
        .assert_see_html("https://www.frontiermodelforum.org/updates/progress-update-fmf-technical-committee-advances-implementation-of-white-house-accord-commitments/");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Progress Update: FMF Technical Committee Advances Implementation of White House Accord Commitments")
        .assert_see("Frontier Model Forum Establishes Technical Committee to Advance White House Voluntary Commitments")
        .assert_see_html("id=\"fmf-accord-progress-2026-12-23\"")
        .assert_see_html("id=\"fmf-technical-committee-2026-12-04\"")
        .assert_see_html(
            "https:&#x2f;&#x2f;www.frontiermodelforum.org&#x2f;updates&#x2f;progress-update-fmf-technical-committee-advances-implementation-of-white-house-accord-commitments&#x2f;",
        );
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("Newsletter")
        .assert_see("&#x2f;updates&#x2f;fmf-accord-progress&#x2f;")
        .assert_see("Last reviewed")
        .assert_see("Dec 26, 2026");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/fmf-accord-progress/");
}

#[laravel::test]
async fn december_28_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/anthropic-aird-risk-update/")
        .await
        .assert_ok()
        .assert_see("Anthropic publishes AI R&D Risk Update: December 2026")
        .assert_see("On December 10, 2026, Anthropic published")
        .assert_see("This report is an update to our August 2026 Risk Report in which we discuss the risk implications of a recently developed internal model (“Model 7”) that crosses our Responsible Scaling Policy’s (RSP) threshold for “Automated R&D in key domains.”")
        .assert_see("This does not mean that we believe our models are capable of fully automating AI R&D—in fact, we believe this is not the case.")
        .assert_see("In our August Risk Report, we said that catastrophic risks from this threat model were low. We now think the best way to describe these catastrophic risks is as “uncertain.”")
        .assert_see("We have chosen to delay this training run by at least six weeks, from November 2026 to January 2027, primarily in order to allow time for us to strengthen the security measures protecting its model weights and to make general progress on alignment.")
        .assert_see("We have experimentally adopted a policy that, for the first 14 days after training each model that advances the frontier of capabilities, we will not apply that model to research aimed at improving the capabilities of future frontier AI models.")
        .assert_see("(This policy was not in effect for the internal deployment of existing models described in this update and may be revised over time.)")
        .assert_see("This is Anthropic’s own account. It is not independent verification, not a law, and not an RSI ban.")
        .assert_see("The report itself says the models are not capable of fully automating AI R&D.")
        .assert_see("The report is dated December 10, 2026.")
        .assert_see_html("https://www.anthropic.com/document/dec-2026-aird-risk-update")
        .assert_see_html("href=\"/updates/anthropic-speed-limit-pilot/\"")
        .assert_see_html("href=\"/updates/anthropic-ai-rd-automation/\"")
        .assert_dont_see("threshold1")
        .assert_dont_see("fully automating AI R&D is already underway");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("AI is, in many ways, even more dangerous than nuclear weapons.")
        .assert_see("Not only could it destabilize our banking system, healthcare system and critical infrastructure, but experts increasingly warn it poses an EXISTENTIAL threat to humanity.")
        .assert_see("CONGRESS MUST ACT")
        .assert_see("does not itself say “pause” or “ban superintelligence.”")
        .assert_see("This is one senator’s statement. It is not legislation, and it is not a pause in force.")
        .assert_see("Sen. Bernie Sanders")
        .assert_see("December 27, 2026")
        .assert_see_html("https://x.com/BernieSanders/status/2137322641950425233")
        .assert_see("pause advanced AI and force the administration to negotiate a treaty with China to ban superintelligence.");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("AI R&D Risk Update: December 2026")
        .assert_see("AI is even more dangerous than nuclear weapons (X post)")
        .assert_see_html("id=\"anthropic-dec-2026-aird-risk-update\"")
        .assert_see_html("id=\"sanders-x-2026-12-27\"")
        .assert_see_html(
            "https:&#x2f;&#x2f;www.anthropic.com&#x2f;document&#x2f;dec-2026-aird-risk-update",
        )
        .assert_see_html(
            "https:&#x2f;&#x2f;x.com&#x2f;BernieSanders&#x2f;status&#x2f;2137322641950425233",
        );
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("Newsletter")
        .assert_see("&#x2f;updates&#x2f;anthropic-aird-risk-update&#x2f;")
        .assert_see("Last reviewed")
        .assert_see("Dec 28, 2026");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/anthropic-aird-risk-update/");
}

#[laravel::test]
async fn december_29_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/house-ai-framework-wiener/")
        .await
        .assert_ok()
        .assert_see("House Democrats’ AI framework calls for recursive self-improvement rules")
        .assert_see("A December 16 policy framework from a House Democratic commission calls for regulating potentially dangerous recursive self-improvement, and Rep.-elect Scott Wiener warned about the risk in a December 27 Los Angeles Times report.")
        .assert_see("On December 16, 2026, House Democratic Leader Hakeem Jeffries released a policy framework called the")
        .assert_see("outlines a broad policy approach for the 120th Congress")
        .assert_see("The American people cannot rely on private sector self-policing. Frontier AI research must be transparent and subject to meaningful oversight, including regulation of potentially dangerous recursive self-improvement (RSI) capabilities, independent testing, audits, continuous monitoring, and immediate disclosure of serious security incidents.")
        .assert_see("The federal government must also ensure that the internal research conducted within frontier AI companies is safe, effectively monitored, and appropriately aligned.")
        .assert_see("This is a party policy framework, not an introduced bill or a position adopted by the House.")
        .assert_see("The framework calls for regulating RSI.")
        .assert_see("It does not call for a ban on RSI or superintelligence.")
        .assert_see("No proposed bills were released, however, with the outline.")
        .assert_see("Rep.-elect Scott Wiener (D-San Francisco) said:")
        .assert_see("We need to slow down advanced development")
        .assert_see("We are on the brink of recursive self-improvement, which just creates unbelievable risk for loss of control.")
        .assert_see("These are one representative-elect’s remarks as reported by the press, not legislation.")
        .assert_see_html("https://democraticleader.house.gov/sites/evo-subsites/democraticleader.house.gov/files/evo-media-document/ai-bill-of-rights-a-framework-for-the-future.pdf")
        .assert_see_html("https://www.rollcall.com/2026/12/16/jeffries-unveils-democrats-ai-bill-of-rights-framework")
        .assert_see_html("https://www.latimes.com/politics/story/2026-12-27/how-californians-in-congress-seek-to-lead-on-federal-ai-safety")
        .assert_dont_see("does not call for a ban.")
        .assert_dont_see("Ted Lieu")
        .assert_dont_see("breaking news");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("The American people cannot rely on private sector self-policing. Frontier AI research must be transparent and subject to meaningful oversight, including regulation of potentially dangerous recursive self-improvement (RSI) capabilities, independent testing, audits, continuous monitoring, and immediate disclosure of serious security incidents.")
        .assert_see("The federal government must also ensure that the internal research conducted within frontier AI companies is safe, effectively monitored, and appropriately aligned.")
        .assert_see("House Democratic Commission on AI and the Innovation Economy")
        .assert_see("House Democrats")
        .assert_see("December 16, 2026")
        .assert_see("From the Commission’s")
        .assert_see("released December 16, 2026, according to")
        .assert_see("This is a policy framework, not an introduced bill. It does not call for a ban on RSI or superintelligence.")
        .assert_see("We are on the brink of recursive self-improvement, which just creates unbelievable risk for loss of control.")
        .assert_see("We need to slow down advanced development")
        .assert_see("Los Angeles Times")
        .assert_see("Rep.-elect Scott Wiener")
        .assert_see("U.S. House of Representatives")
        .assert_see("December 27, 2026")
        .assert_see("Quoted in a December 27, 2026")
        .assert_see("These are one representative-elect’s remarks as reported by the press, not legislation.")
        .assert_see_html("id=\"house-democrats-ai-bill-of-rights\"")
        .assert_see_html("id=\"scott-wiener-rsi-2026-12-27\"")
        .assert_see_html("https://democraticleader.house.gov/sites/evo-subsites/democraticleader.house.gov/files/evo-media-document/ai-bill-of-rights-a-framework-for-the-future.pdf")
        .assert_see_html("https://www.latimes.com/politics/story/2026-12-27/how-californians-in-congress-seek-to-lead-on-federal-ai-safety")
        .assert_dont_see("Ted Lieu")
        .assert_dont_see("does not call for a ban.");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("AI Bill of Rights — A Framework for the Future")
        .assert_see("Jeffries unveils Democrats’ AI ‘bill of rights’ framework")
        .assert_see("Washington failed on AI safety all year. How Californians in Congress want to change that")
        .assert_see("House Democratic Commission on AI and the Innovation Economy")
        .assert_see("Roll Call · Allison Mollenkamp")
        .assert_see("Los Angeles Times · Clara Harter")
        .assert_see_html("id=\"house-dem-commission-ai-bill-of-rights-2026-12-16\"")
        .assert_see_html("id=\"roll-call-house-ai-framework-2026-12-16\"")
        .assert_see_html("id=\"latimes-california-ai-safety-2026-12-27\"")
        .assert_see_html(
            "https:&#x2f;&#x2f;democraticleader.house.gov&#x2f;sites&#x2f;evo-subsites&#x2f;democraticleader.house.gov&#x2f;files&#x2f;evo-media-document&#x2f;ai-bill-of-rights-a-framework-for-the-future.pdf",
        )
        .assert_see_html(
            "https:&#x2f;&#x2f;www.rollcall.com&#x2f;2026&#x2f;12&#x2f;16&#x2f;jeffries-unveils-democrats-ai-bill-of-rights-framework",
        )
        .assert_see_html(
            "https:&#x2f;&#x2f;www.latimes.com&#x2f;politics&#x2f;story&#x2f;2026-12-27&#x2f;how-californians-in-congress-seek-to-lead-on-federal-ai-safety",
        );
    app.get("/human-oversight/")
        .await
        .assert_ok()
        .assert_see("As checked on December 30, 2026, the latest action is that referral.")
        .assert_dont_see("As checked on December 29, 2026, the latest action is that referral.")
        .assert_dont_see("As checked on December 16, 2026, the latest action is that referral.");
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("Newsletter")
        .assert_see("House Democrats’ AI framework calls for recursive self-improvement rules")
        .assert_see("&#x2f;updates&#x2f;house-ai-framework-wiener&#x2f;")
        .assert_see("Last reviewed")
        .assert_see("Dec 29, 2026");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/house-ai-framework-wiener/");
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/house-ai-framework-wiener/");
}

#[laravel::test]
async fn favicon_ico_returns_an_icon_instead_of_the_not_found_page(app: Application) {
    let body = app
        .get("/favicon.ico")
        .await
        .assert_ok()
        .assert_header("content-type", "image/x-icon")
        .text();
    assert!(
        !body.contains("This page isn’t here."),
        "favicon.ico should not return the not-found page"
    );
    assert!(
        !body.contains("<!doctype html>"),
        "favicon.ico should not return HTML"
    );
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html("href=\"/media/emblem.svg\"")
        .assert_see_html("href=\"/media/emblem-32.png\"")
        .assert_see_html("href=\"/media/emblem-180.png\"");
}

fn share_metadata_urls(html: &str) -> Vec<&str> {
    let mut urls = Vec::new();
    for marker in [
        "rel=\"canonical\" href=\"",
        "rel=\"alternate\" type=\"application/rss+xml\" title=\"ai hope\" href=\"",
        "property=\"og:url\" content=\"",
        "property=\"og:image\" content=\"",
        "name=\"twitter:image\" content=\"",
    ] {
        if let Some(start) = html.find(marker) {
            let rest = &html[start + marker.len()..];
            let end = rest.find('"').expect("share metadata URL should close");
            urls.push(&rest[..end]);
        }
    }
    urls
}

#[laravel::test]
async fn update_articles_use_article_open_graph_and_clean_share_urls(app: Application) {
    let article = app
        .get("/updates/metr-anthropic-assessments/")
        .await
        .assert_ok()
        .text();
    assert!(
        article.contains("property=\"og:type\" content=\"article\""),
        "update articles should use og:type article"
    );
    assert!(
        article.contains("property=\"article:modified_time\" content=\"2026-12-24\""),
        "update articles should expose article:modified_time from checked"
    );
    assert!(
        !article.contains("property=\"og:type\" content=\"website\""),
        "update articles should not keep og:type website"
    );

    for path in ["/", "/updates/", "/on-the-record/"] {
        let body = app.get(path).await.assert_ok().text();
        assert!(
            body.contains("property=\"og:type\" content=\"website\""),
            "{path} should keep og:type website"
        );
        assert!(
            !body.contains("property=\"og:type\" content=\"article\""),
            "{path} should not use og:type article"
        );
        assert!(
            !body.contains("property=\"article:modified_time\""),
            "{path} should omit article:modified_time"
        );
    }

    for path in [
        "/",
        "/updates/",
        "/updates/metr-anthropic-assessments/",
        "/on-the-record/",
    ] {
        let body = app.get(path).await.assert_ok().text();
        let urls = share_metadata_urls(&body);
        assert_eq!(
            urls.len(),
            5,
            "{path} should emit canonical, RSS, og:url, og:image and twitter:image"
        );
        for url in urls {
            assert!(
                url.starts_with("https://aihope.fyi"),
                "{path} share URL should be an absolute https URL, got {url}"
            );
            assert!(
                !url.contains("&#x2f;"),
                "{path} share URL should not escape slashes, got {url}"
            );
        }
        assert!(
            body.contains(
                "rel=\"alternate\" type=\"application/rss+xml\" title=\"ai hope\" href=\"https://aihope.fyi/feed.xml\""
            ),
            "{path} should advertise the absolute RSS URL"
        );
        assert!(
            body.contains("rel=\"canonical\" href=\"https://aihope.fyi"),
            "{path} should emit an unescaped canonical URL"
        );
        assert!(
            !body.contains("https:&#x2f;&#x2f;aihope.fyi"),
            "{path} should not HTML-escape share metadata URLs"
        );
    }
}

#[laravel::test]
async fn static_media_feed_assets_and_html_keep_explicit_cache_headers(app: Application) {
    for path in [
        "/media/prevent-extinction.svg",
        "/media/prevent-extinction-1080x1350.png",
        "/media/social-card-1200x630.png",
        "/media/car-magnet.jpg",
        "/media/prevent-extinction-a4.pdf",
    ] {
        app.get(path).await.assert_ok().assert_header(
            "cache-control",
            "public, max-age=86400, stale-while-revalidate=604800",
        );
    }
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_header("cache-control", "public, max-age=300");
    let manifest: Vec<serde_json::Value> =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/site.json"))).unwrap();
    for content_type in ["text/css; charset=utf-8", "text/javascript; charset=utf-8"] {
        let asset = manifest
            .iter()
            .find(|item| item["content_type"] == content_type)
            .unwrap();
        app.get(asset["path"].as_str().unwrap())
            .await
            .assert_ok()
            .assert_header("cache-control", "public, max-age=31536000, immutable");
    }
    for path in ["/", "/updates/", "/updates/metr-anthropic-assessments/"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_header("cache-control", "no-cache");
    }
}

#[laravel::test]
async fn apple_touch_icon_png_returns_the_root_icon(app: Application) {
    let body = app
        .get("/apple-touch-icon.png")
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .text();
    assert!(
        !body.contains("This page isn’t here."),
        "apple-touch-icon.png should not return the not-found page"
    );
    assert!(
        !body.contains("<!doctype html>"),
        "apple-touch-icon.png should not return HTML"
    );
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html("href=\"/media/emblem-180.png\"");
}

#[laravel::test]
async fn the_not_found_page_omits_canonical_open_graph_url_and_editorial_actions(app: Application) {
    for path in ["/does-not-exist", "/404/"] {
        let body = app.get(path).await.assert_not_found().text();
        assert!(
            body.contains("This page isn’t here."),
            "{path} should render the not-found page"
        );
        assert!(
            body.contains("noindex, nofollow"),
            "{path} should stay noindex"
        );
        assert!(
            !body.contains("rel=\"canonical\""),
            "{path} should omit the canonical link"
        );
        assert!(
            !body.contains("property=\"og:url\""),
            "{path} should omit og:url"
        );
        assert!(
            body.contains("property=\"og:type\" content=\"website\""),
            "{path} should keep og:type website"
        );
        assert!(
            body.contains(
                "rel=\"alternate\" type=\"application/rss+xml\" title=\"ai hope\" href=\"https://aihope.fyi/feed.xml\""
            ),
            "{path} should advertise the absolute RSS URL"
        );
        assert!(
            body.contains(
                "property=\"og:image\" content=\"https://aihope.fyi/media/social-card-1200x630.png\""
            ),
            "{path} should emit an unescaped og:image URL"
        );
        assert!(
            !body.contains("editorial-actions"),
            "{path} should omit editorial actions"
        );
        assert!(
            !body.contains("Edit this page"),
            "{path} should omit Edit this page"
        );
        assert!(
            !body.contains("Suggest a correction"),
            "{path} should omit Suggest a correction"
        );
        for href in [
            "/what-is-rsi/",
            "/on-the-record/",
            "/updates/",
            "/sources/",
            "/",
        ] {
            assert!(
                body.contains(&format!("href=\"{href}\"")),
                "{path} should link to {href}"
            );
        }
        assert!(
            body.contains(">Newsletter</a>"),
            "{path} should label the /updates/ recovery link Newsletter"
        );
        assert!(
            !body.contains(">Updates</a>"),
            "{path} should not label the /updates/ recovery link Updates"
        );
    }
    app.get("/what-is-rsi/")
        .await
        .assert_ok()
        .assert_see_html("rel=\"canonical\"")
        .assert_see_html("property=\"og:url\"")
        .assert_see("Edit this page")
        .assert_see("Suggest a correction");
}

fn sitemap_lastmod(sitemap: &str, loc: &str) -> String {
    let marker = format!("<loc>{loc}</loc><lastmod>");
    let start = sitemap
        .find(&marker)
        .unwrap_or_else(|| panic!("sitemap should include {loc}"));
    let rest = &sitemap[start + marker.len()..];
    rest[..rest.find("</lastmod>").expect("lastmod should close")].to_owned()
}

fn jsonld_date_modified(html: &str) -> String {
    let marker = "<script type=\"application/ld+json\">";
    let start = html.find(marker).expect("page should include JSON-LD");
    let rest = &html[start + marker.len()..];
    let end = rest.find("</script>").expect("JSON-LD script should close");
    let document: serde_json::Value = serde_json::from_str(&rest[..end]).unwrap();
    document["@graph"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["@type"] == "WebPage")
        .and_then(|node| node["dateModified"].as_str())
        .expect("WebPage JSON-LD should include dateModified")
        .to_owned()
}

#[laravel::test]
async fn aggregate_pages_report_the_newest_rendered_review_date(app: Application) {
    let sitemap = app.get("/sitemap.xml").await.assert_ok().text();
    let home_lastmod = sitemap_lastmod(&sitemap, "https://aihope.fyi/");
    let updates_lastmod = sitemap_lastmod(&sitemap, "https://aihope.fyi/updates/");
    let record_lastmod = sitemap_lastmod(&sitemap, "https://aihope.fyi/on-the-record/");
    let sources_lastmod = sitemap_lastmod(&sitemap, "https://aihope.fyi/sources/");
    assert!(
        home_lastmod.as_str() >= "2026-12-24",
        "homepage lastmod should follow the newest published record, got {home_lastmod}"
    );
    assert_eq!(updates_lastmod, "2027-01-01");
    assert_eq!(record_lastmod, "2027-01-01");
    assert_eq!(sources_lastmod, "2027-01-01");
    assert_ne!(
        sitemap_lastmod(&sitemap, "https://aihope.fyi/"),
        "2026-12-10",
        "homepage lastmod should not stay on the homepage frontmatter date"
    );

    let home = app.get("/").await.assert_ok().text();
    let updates = app.get("/updates/").await.assert_ok().text();
    let record = app.get("/on-the-record/").await.assert_ok().text();
    let sources = app.get("/sources/").await.assert_ok().text();
    let videos = app.get("/videos/").await.assert_ok().text();
    let share = app.get("/share/").await.assert_ok().text();
    assert_eq!(jsonld_date_modified(&home), home_lastmod);
    assert_eq!(jsonld_date_modified(&updates), updates_lastmod);
    assert_eq!(jsonld_date_modified(&record), record_lastmod);
    assert_eq!(jsonld_date_modified(&sources), sources_lastmod);
    assert_eq!(
        jsonld_date_modified(&videos),
        sitemap_lastmod(&sitemap, "https://aihope.fyi/videos/")
    );
    assert_eq!(
        jsonld_date_modified(&share),
        sitemap_lastmod(&sitemap, "https://aihope.fyi/share/")
    );
}

#[laravel::test]
async fn the_car_magnet_is_listed_as_a_magnet_with_the_owner_supplied_etsy_link(app: Application) {
    let listing = "https:&#x2f;&#x2f;yourtorstore.etsy.com&#x2f;listing&#x2f;4644818750";
    let markdown_listing = "https://yourtorstore.etsy.com/listing/4644818750";
    let prevent_listing = "https:&#x2f;&#x2f;www.etsy.com&#x2f;listing&#x2f;4651895354&#x2f;prevent-extinction-demand-human";
    let prevent_markdown_listing =
        "https://www.etsy.com/listing/4651895354/prevent-extinction-demand-human";
    app.get("/share/")
        .await
        .assert_ok()
        .assert_see("Share")
        .assert_see("Ways to put car magnets and printable posters in front of more people: “Keep humans in control of AI,” “Prevent Extinction - Demand Human Oversight,” and downloads you can share.")
        .assert_see("CAR MAGNET")
        .assert_see("Keep humans in control of AI")
        .assert_see("Prevent Extinction - Demand Human Oversight")
        .assert_see("car magnet")
        .assert_see("10 × 3")
        .assert_see("$9.99")
        .assert_see("KEEP HUMANS IN CONTROL OF AI")
        .assert_see("PREVENT EXTINCTION")
        .assert_see("DEMAND HUMAN OVERSIGHT")
        .assert_see("Get the car magnet")
        .assert_see("Buying the car magnet helps pay to keep aihope.fyi online and continue collecting and sharing research.")
        .assert_see("Printable posters")
        .assert_see("Prevent Extinction")
        .assert_see("Anyone may reuse")
        .assert_see_html(listing)
        .assert_see_html(prevent_listing)
        .assert_see_html("id=\"car-magnet\"")
        .assert_see_html("id=\"car-magnet-prevent-extinction\"")
        .assert_see_html("id=\"printable-posters\"")
        .assert_see_html("/media/car-magnet.jpg")
        .assert_see_html("/media/car-magnet-prevent-extinction.jpg")
        .assert_see("prevent-extinction.svg")
        .assert_see("Download Original SVG")
        .assert_see_html("width=\"1200\"")
        .assert_see_html("height=\"1200\"")
        .assert_see_html("loading=\"lazy\"")
        .assert_see("Blue 10 × 3 in car magnet reading KEEP HUMANS IN CONTROL OF AI and AIHOPE.FYI on the rear of a car.")
        .assert_see("A blue 10 × 3 in car magnet reads “KEEP HUMANS IN CONTROL OF AI,” with the Human Oversight emblem and AIHOPE.FYI.")
        .assert_see("Black 10 × 3 in car magnet reading PREVENT EXTINCTION, DEMAND HUMAN OVERSIGHT and aihope.fyi on the rear of a car.")
        .assert_see("A black 10 × 3 in car magnet reads “PREVENT EXTINCTION,” with “DEMAND HUMAN OVERSIGHT” in an orange band and aihope.fyi.")
        .assert_see("Keep humans in control of AI car magnet on Etsy")
        .assert_see("Prevent Extinction - Demand Human Oversight car magnet on Etsy")
        .assert_see_html("tormiller.net")
        .assert_dont_see("adhesive sticker")
        .assert_dont_see("decal")
        .assert_dont_see("car sticker")
        .assert_dont_see("See the car magnet on Etsy");
    app.get("/media/car-magnet.jpg")
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");
    app.get("/media/car-magnet-prevent-extinction.jpg")
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg");
    app.get("/contribute/")
        .await
        .assert_ok()
        .assert_see("car magnet")
        .assert_see("10 × 3")
        .assert_see("$9.99")
        .assert_see("Buying the car magnet helps pay to keep aihope.fyi online and continue collecting and sharing research.")
        .assert_see("A black 10 × 3 in car magnet reads “PREVENT EXTINCTION,” with “DEMAND HUMAN OVERSIGHT” in an orange band and aihope.fyi.")
        .assert_see_html(markdown_listing)
        .assert_see_html(prevent_markdown_listing)
        .assert_see("/share/#car-magnet")
        .assert_see("/share/#car-magnet-prevent-extinction")
        .assert_see_html("<a href=\"https://yourtorstore.etsy.com/listing/4644818750\" rel=\"noopener noreferrer\">Get the blue car magnet</a>")
        .assert_see_html("<a href=\"/share/#car-magnet\" rel=\"noopener noreferrer\">blue magnet on the Share page</a>")
        .assert_see_html("<a href=\"https://www.etsy.com/listing/4651895354/prevent-extinction-demand-human\" rel=\"noopener noreferrer\">Get the Prevent Extinction car magnet</a>")
        .assert_see_html("<a href=\"/share/#car-magnet-prevent-extinction\" rel=\"noopener noreferrer\">Prevent Extinction magnet on the Share page</a>")
        .assert_dont_see_html(">Get the car magnet</a>")
        .assert_dont_see_html(">Share page</a>")
        .assert_dont_see("adhesive sticker")
        .assert_dont_see("decal")
        .assert_dont_see("car sticker")
        .assert_dont_see("posters page");
    app.get("/")
        .await
        .assert_ok()
        .assert_see("CAR MAGNET")
        .assert_see("Put the message on your car.")
        .assert_see("car magnet")
        .assert_see("10 × 3")
        .assert_see("$9.99")
        .assert_see("Get the car magnet")
        .assert_see("Buying the car magnet helps pay to keep aihope.fyi online and continue collecting and sharing research.")
        .assert_see("Prefer print? Download the free printable posters")
        .assert_see_html(listing)
        .assert_see("/share/#printable-posters")
        .assert_see_html("/media/car-magnet.jpg")
        .assert_dont_see_html("/media/car-magnet-prevent-extinction.jpg")
        .assert_dont_see("adhesive sticker")
        .assert_dont_see("decal")
        .assert_dont_see("car sticker")
        .assert_dont_see("posters page")
        .assert_dont_see_html("href=\"/posters/");
    app.get("/privacy/")
        .await
        .assert_ok()
        .assert_see("The car magnet listings are on Etsy.")
        .assert_dont_see("decal")
        .assert_dont_see("car sticker");
}

#[laravel::test]
async fn the_header_keeps_one_nav_and_a_mobile_menu_control(app: Application) {
    let pages = [
        ("/", None),
        ("/what-is-rsi/", Some("/what-is-rsi/")),
        ("/videos/", Some("/videos/")),
        ("/on-the-record/", Some("/on-the-record/")),
        ("/share/", Some("/share/")),
        ("/updates/", Some("/updates/")),
    ];
    for (path, current) in pages {
        let body = app.get(path).await.assert_ok().text();
        assert_eq!(
            body.matches("<nav id=\"primary-nav\" aria-label=\"Navigation\">")
                .count(),
            1,
            "{path} should keep one primary navigation landmark"
        );
        assert!(
            body.contains(
                "<button type=\"button\" class=\"nav-toggle\" aria-expanded=\"false\" aria-controls=\"primary-nav\" aria-label=\"Menu\">"
            ),
            "{path} should include the mobile menu button"
        );
        assert!(
            body.contains("<nav id=\"primary-nav\" aria-label=\"Navigation\">"),
            "{path} should keep the primary nav id"
        );
        assert!(
            !body.contains("<details class=\"site-nav\">"),
            "{path} should not hide desktop nav behind a closed disclosure"
        );
        assert_eq!(
            body.matches("class=\"nav-toggle\"").count(),
            1,
            "{path} should not duplicate the menu control"
        );
        let nav_start = body
            .find("<nav id=\"primary-nav\" aria-label=\"Navigation\">")
            .expect("primary nav should be present");
        let nav = &body[nav_start
            ..nav_start
                + body[nav_start..]
                    .find("</nav>")
                    .expect("primary nav should close")];
        for (href, label) in [
            ("&#x2f;what-is-rsi&#x2f;", "What is RSI?"),
            ("&#x2f;videos&#x2f;", "Videos"),
            ("&#x2f;on-the-record&#x2f;", "On the record"),
            ("&#x2f;share&#x2f;", "Share"),
            ("&#x2f;updates&#x2f;", "Newsletter"),
        ] {
            assert!(
                nav.contains(&format!("href=\"{href}\"")),
                "{path} should keep the {label} nav link"
            );
            assert!(
                nav.contains(label),
                "{path} should keep the {label} nav label"
            );
        }
        match current {
            Some(current_path) => {
                let escaped = current_path.replace('/', "&#x2f;");
                let marker = format!("href=\"{escaped}\" aria-current=\"page\"");
                let expected_count = if path == "/updates/" { 2 } else { 1 };
                assert_eq!(
                    body.matches(&marker).count(),
                    expected_count,
                    "{path} should mark {current_path} as the current page {expected_count} time(s)"
                );
            }
            None => assert!(
                !body.contains("aria-current=\"page\""),
                "the homepage should not mark a primary nav item as current"
            ),
        }
    }
    app.get("/assets/site.css")
        .await
        .assert_ok()
        .assert_see(".nav-toggle")
        .assert_see(".nav-toggle-icon")
        .assert_see("html.nav-ready")
        .assert_see("data-nav-open")
        .assert_dont_see("::details-content");
    app.get("/assets/site.js")
        .await
        .assert_ok()
        .assert_see("nav-ready")
        .assert_see("aria-expanded")
        .assert_see("Escape");
}

#[laravel::test]
async fn pages_advertise_the_paper_theme_color(app: Application) {
    for path in ["/", "/what-is-rsi/", "/does-not-exist", "/404/"] {
        let request = app.get(path).await;
        let is_not_found = path == "/does-not-exist" || path == "/404/";
        let body = if is_not_found {
            request.assert_not_found().text()
        } else {
            request.assert_ok().text()
        };
        assert!(
            body.contains("<meta name=\"theme-color\" content=\"#faf7ef\">"),
            "{path} should advertise the paper theme color"
        );
        if is_not_found {
            assert!(
                body.contains("This page isn’t here."),
                "{path} should render the not-found page"
            );
        }
        if path == "/what-is-rsi/" {
            assert!(
                body.contains("What is recursive self-improvement?"),
                "the article path should render the RSI article"
            );
        }
        if path == "/" {
            assert!(
                body.contains("Keep humans"),
                "the home path should render the homepage"
            );
        }
    }
}

#[laravel::test]
async fn december_30_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/suleyman-ai-oversight-december-30/")
        .await
        .assert_ok()
        .assert_see("Suleyman calls for AI slowdown as House committee sets February hearing")
        .assert_see("Mustafa Suleyman called on December 29, 2026, for regulating autonomous recursive self-improvement, and House Energy and Commerce Democrats announced a February 9, 2027 hearing with AI company leaders.")
        .assert_see("This is really dangerous and autonomous RSI needs regulation and a coordinated slow down now")
        .assert_see("I fully support sensible regulations and a coordinated slowdown")
        .assert_see("An agent that earns its own income and pays its own way should be banned outright")
        .assert_see("These are his personal predictions and opinions.")
        .assert_see("he does not call for a ban on all recursive self-improvement.")
        .assert_see("The American people want Congress to establish rules of the road for AI, and we are ready to deliver strong, enforceable guardrails")
        .assert_see("Dario Amodei (Anthropic), Sundar Pichai (Google and Alphabet), Mark Zuckerberg (Meta), Sam Altman (OpenAI), and Elon Musk (SpaceX)")
        .assert_see("It does not give a time or location for the hearing and does not mention recursive self-improvement.")
        .assert_see("Today, every research job at OpenAI involving inference must be covered by an approved safety case before it can run. Control Room, a central system to track model workloads across our research infrastructure, automatically enforces this requirement.")
        .assert_see("From September through November, we documented at least 41 pauses in model output across our mainline frontier reinforcement learning and post-training runs. Failures of monitoring or other controls accounted for 33 of them. Seven investigations into model behavior accounted for the other eight.")
        .assert_see("This is OpenAI’s account of its own controls.")
        .assert_see("Existential Safety remains the weakest domain industry-wide. No company scored above a D-, and seven of eleven received an F.")
        .assert_see("It says Anthropic, Google DeepMind, and OpenAI each scored D- in that domain.")
        .assert_see("These are assessments by the Institute’s panel of experts.")
        .assert_see_html("https://x.com/mustafasuleyman/status/2137942334503370810")
        .assert_see_html("https://democrats-energycommerce.house.gov/media/press-releases/pallone-announces-february-9-hearing-ai-ceos")
        .assert_see_html("https://openai.com/index/openai-safety-cases-update/")
        .assert_see_html("https://futureoflife.org/ai-safety-index-winter-2026/")
        .assert_see_html("https://x.com/FLI_org/status/2131042906039271837")
        .assert_see_html("href=\"/updates/openai-eim1-goal-drift/\"")
        .assert_dont_see("house-ec-ai-ceo-hearing-2027-02-09")
        .assert_dont_see("verified by")
        .assert_dont_see("READY");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("The American people want Congress to establish rules of the road for AI, and we are ready to deliver strong, enforceable guardrails")
        .assert_see("Frank Pallone, Jr., incoming Energy and Commerce Committee Chairman")
        .assert_see("The announcement is not legislation.")
        .assert_see("This is really dangerous and autonomous RSI needs regulation and a coordinated slow down now")
        .assert_see("I fully support sensible regulations and a coordinated slowdown")
        .assert_see("An agent that earns its own income and pays its own way should be banned outright")
        .assert_see("Mustafa Suleyman")
        .assert_see("Microsoft AI")
        .assert_see("Today, every research job at OpenAI involving inference must be covered by an approved safety case before it can run. Control Room, a central system to track model workloads across our research infrastructure, automatically enforces this requirement.")
        .assert_see("From September through November, we documented at least 41 pauses in model output across our mainline frontier reinforcement learning and post-training runs.")
        .assert_see("Control Room currently requires research workloads to be registered under an approved safety case, and we are working to improve its automated controls to detect deviations from the conditions of their case, and to take actions in response.")
        .assert_see("Existential Safety remains the weakest domain industry-wide. No company scored above a D-, and seven of eleven received an F.")
        .assert_see("Despite leading the industry in safety research and internal monitoring, Anthropic, Google DeepMind, and OpenAI scored only D- in Existential Safety, as reviewers weighed their frontier ambitions against their lack of credible control plans.")
        .assert_see("Future of Life Institute")
        .assert_see("The Institute advocates reducing large-scale risks from advanced AI.")
        .assert_see_html("id=\"frank-pallone-ai-hearing-2026-12-29\"")
        .assert_see_html("id=\"mustafa-suleyman-rsi-2026-12-29\"")
        .assert_see_html("id=\"openai-safety-cases-2026-12-22\"")
        .assert_see_html("id=\"fli-existential-safety-winter-2026\"")
        .assert_see_html("id=\"mustafa-suleyman\"")
        .assert_see_html("https://democrats-energycommerce.house.gov/media/press-releases/pallone-announces-february-9-hearing-ai-ceos")
        .assert_see_html("https://x.com/mustafasuleyman/status/2137942334503370810")
        .assert_see_html("https://openai.com/index/openai-safety-cases-update/")
        .assert_see_html("https://futureoflife.org/ai-safety-index-winter-2026/");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Pallone Announces February 9 Hearing with AI CEOs")
        .assert_see("15 Predictions for AI in 2027 (X article)")
        .assert_see("An update on OpenAI’s approach to safety cases")
        .assert_see("AI Safety Index — Winter 2026")
        .assert_see("Future of Life Institute announces the Winter 2026 AI Safety Index (X post)")
        .assert_see("House Energy and Commerce Committee Democrats")
        .assert_see("Mustafa Suleyman (@mustafasuleyman) · X")
        .assert_see("Future of Life Institute (@FLI_org) · X")
        .assert_see_html("id=\"house-ec-ai-ceo-hearing-2026-12-29\"")
        .assert_see_html("id=\"suleyman-15-predictions-2027\"")
        .assert_see_html("id=\"openai-safety-cases-update-2026-12-22\"")
        .assert_see_html("id=\"fli-ai-safety-index-winter-2026\"")
        .assert_see_html("id=\"fli-ai-safety-index-winter-2026-announcement\"")
        .assert_see_html(
            "https:&#x2f;&#x2f;democrats-energycommerce.house.gov&#x2f;media&#x2f;press-releases&#x2f;pallone-announces-february-9-hearing-ai-ceos",
        )
        .assert_see_html("https:&#x2f;&#x2f;x.com&#x2f;mustafasuleyman&#x2f;status&#x2f;2137942334503370810")
        .assert_see_html("https:&#x2f;&#x2f;openai.com&#x2f;index&#x2f;openai-safety-cases-update&#x2f;")
        .assert_see_html("https:&#x2f;&#x2f;futureoflife.org&#x2f;ai-safety-index-winter-2026&#x2f;")
        .assert_see_html("https:&#x2f;&#x2f;x.com&#x2f;FLI_org&#x2f;status&#x2f;2131042906039271837");
    app.get("/corrections/")
        .await
        .assert_ok()
        .assert_see("December 30, 2026")
        .assert_see("now includes OpenAI’s December 23, 2026 update")
        .assert_see(
            "The note’s quotations also now use the current spelling “EIM-1” instead of “EIM1”.",
        );
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("Newsletter")
        .assert_see("Suleyman calls for AI slowdown as House committee sets February hearing")
        .assert_see("&#x2f;updates&#x2f;suleyman-ai-oversight-december-30&#x2f;")
        .assert_see("Last reviewed")
        .assert_see("Dec 30, 2026");
    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/suleyman-ai-oversight-december-30/");
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("https://aihope.fyi/updates/suleyman-ai-oversight-december-30/");
}

#[laravel::test]
async fn footer_nav_marks_the_current_page(app: Application) {
    let links = [
        ("/about/", "About"),
        ("/sources/", "Sources"),
        ("/updates/", "Newsletter"),
        ("/privacy/", "Privacy"),
    ];
    for path in [
        "/",
        "/about/",
        "/sources/",
        "/updates/",
        "/privacy/",
        "/what-is-rsi/",
    ] {
        let body = app.get(path).await.assert_ok().text();
        let start = body
            .find("<footer class=\"site-footer\">")
            .expect("footer should be present");
        let footer = &body[start..];
        let nav_start = footer
            .find("<nav aria-label=\"More\">")
            .expect("footer nav should be present");
        let nav = &footer[nav_start..];
        let nav = &nav[..nav.find("</nav>").expect("footer nav should close")];
        for (href, label) in links {
            let escaped = href.replace('/', "&#x2f;");
            let current = if path == href {
                " aria-current=\"page\""
            } else {
                ""
            };
            let expected = format!("<a href=\"{}\"{}>{}</a>", escaped, current, label);
            assert!(
                nav.contains(&expected),
                "{path} footer should contain {expected}; got {nav}"
            );
        }
        let expected_count = if links.iter().any(|(href, _)| *href == path) {
            1
        } else {
            0
        };
        assert_eq!(
            nav.matches("aria-current=\"page\"").count(),
            expected_count,
            "{path} should mark only its own footer link"
        );
    }
}

#[laravel::test]
async fn december_31_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/ai-oversight-december-31/")
        .await
        .assert_ok()
        .assert_see("Amodei urges stronger AI security, even if development slows")
        .assert_see("On December 30, 2026, Anthropic CEO Dario Amodei called for greater investment in AI security, and Melanie Mitchell questioned whether recursive self-improvement would happen soon.")
        .assert_see("There are no signs of model tampering, insider involvement, or unauthorized access to customer, user, or training data.")
        .assert_see("This is Alphabet’s account.")
        .assert_see("We plan to increase this prioritization even further in January.")
        .assert_see("I continue to think that stopping or pausing AI development is both infeasible and undesirable")
        .assert_see("The declaration is not a court finding.")
        .assert_see("I believe the right response is to greatly ramp up our investment in security, even if it slows down model development.")
        .assert_see("The conclusion is that, while current AI models are improving at solving clear, well-specified problems with verifiable answers (such as the arguably non-recursive improvement of increasing efficiency), they still lack the ability to direct their own investigations and to come up with novel “transformative” ideas that would enable fully automating AI R&D. Whether this missing link will be overcome soon remains an open question.")
        .assert_see("We've got to move as aggressively as we can to pause advanced A.I. and ban superintelligence.")
        .assert_see("Frontier companies are not on track to align a superhuman AI researcher, and using a misaligned superhuman AI researcher for recursive self-improvement is likely to lead to loss of control.")
        .assert_see_html("https://x.com/DarioAmodei/status/2138418069097906601")
        .assert_see_html("https://darioamodei.com/post/we-must-pace-the-frontier-part-2")
        .assert_see_html("https://www.sec.gov/Archives/edgar/data/1652044/000165204426000091/goog-20261224.htm")
        .assert_see_html("https://aiguide.substack.com/p/recursive-self-improvement")
        .assert_see_html("https://abcnews.com/Politics/week-transcript-12-27-26-geoffrey-hinton-sen/story?id=139074509")
        .assert_see_html("https://storage.courtlistener.com/recap/gov.uscourts.rid.63685/gov.uscourts.rid.63685.4.15.pdf")
        .assert_see_html("href=\"/updates/anthropic-speed-limit-pilot/\"")
        .assert_see_html("href=\"/updates/four-states-ai-lawsuit/\"")
        .assert_dont_see("READY")
        .assert_dont_see("source:")
        .assert_dont_see("editorial note")
        .assert_dont_see("verified by");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("I believe the right response is to greatly ramp up our investment in security, even if it slows down model development.")
        .assert_see("Dario Amodei")
        .assert_see("Anthropic")
        .assert_see("December 30, 2026")
        .assert_see_html("id=\"dario-amodei-security-2026-12-30\"")
        .assert_see("The conclusion is that, while current AI models are improving at solving clear, well-specified problems with verifiable answers (such as the arguably non-recursive improvement of increasing efficiency), they still lack the ability to direct their own investigations and to come up with novel “transformative” ideas that would enable fully automating AI R&D. Whether this missing link will be overcome soon remains an open question.")
        .assert_see("Melanie Mitchell")
        .assert_see("Santa Fe Institute")
        .assert_see("December 30, 2026")
        .assert_see_html("id=\"melanie-mitchell-rsi-2026-12-30\"")
        .assert_see("We&#x27;ve got to move as aggressively as we can to pause advanced A.I. and ban superintelligence.")
        .assert_see("Sen. Bernie Sanders")
        .assert_see("U.S. Senate")
        .assert_see("December 27, 2026")
        .assert_see_html("id=\"bernie-sanders-abc-2026-12-27\"")
        .assert_see("Frontier companies are not on track to align a superhuman AI researcher, and using a misaligned superhuman AI researcher for recursive self-improvement is likely to lead to loss of control.")
        .assert_see("Jasmine Wang")
        .assert_see("Formerly OpenAI")
        .assert_see("November 12, 2026")
        .assert_see_html("id=\"jasmine-wang-rsi-2026-11-12\"")
        .assert_see_html("id=\"bernie-sanders-congress-must-act\"");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Dario Amodei on making AI security a top priority (X post)")
        .assert_see("Dario Amodei (@DarioAmodei) · X")
        .assert_see_html("id=\"amodei-x-security-2026-12-30\"")
        .assert_see("We Must Pace the Frontier, Part 2")
        .assert_see("Dario Amodei")
        .assert_see_html("id=\"amodei-pacing-part-2\"")
        .assert_see("Alphabet Form 8-K: Material cybersecurity incident involving Gemini 4")
        .assert_see("Alphabet Inc. · U.S. Securities and Exchange Commission")
        .assert_see_html("id=\"alphabet-8k-gemini-4-2026-12-29\"")
        .assert_see("Recursive? Self? Improvement?")
        .assert_see("Melanie Mitchell · AI: A Guide for Thinking Humans")
        .assert_see_html("id=\"mitchell-recursive-self-improvement-2026-12-30\"")
        .assert_see("&#x27;This Week&#x27; Transcript 12-27-26: Geoffrey Hinton, Sen. Bernie Sanders, Erin Brockovich &amp; Nicole Perlroth")
        .assert_see("ABC News")
        .assert_see_html("id=\"abc-sanders-this-week-2026-12-27\"")
        .assert_see("Declaration of Jasmine Wang, State of Rhode Island v. OpenAI Foundation, Document 4-15")
        .assert_see("Jasmine Wang · U.S. District Court for the District of Rhode Island, via CourtListener")
        .assert_see_html("id=\"jasmine-wang-declaration-2026-12-16\"");
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("Amodei urges stronger AI security, even if development slows")
        .assert_see_html("href=\"&#x2f;updates&#x2f;ai-oversight-december-31&#x2f;\"")
        .assert_see_html("Last reviewed <time datetime=\"2027-01-01\">Jan 1, 2027</time>");
    for path in ["/feed.xml", "/sitemap.xml"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_see("https://aihope.fyi/updates/ai-oversight-december-31/");
    }
}

#[laravel::test]
async fn update_articles_link_back_to_all_updates(app: Application) {
    let link = "<a class=\"back-link\" href=\"/updates/\">← All updates</a>";
    let updates = [
        "/updates/ai-oversight-december-31/",
        "/updates/ai-oversight-january-1/",
        "/updates/alliance-sf-pi-motion/",
        "/updates/anthropic-ai-rd-automation/",
        "/updates/anthropic-aird-risk-update/",
        "/updates/anthropic-hunger-strike/",
        "/updates/anthropic-speed-limit-pilot/",
        "/updates/fmf-accord-progress/",
        "/updates/four-states-ai-lawsuit/",
        "/updates/house-ai-framework-wiener/",
        "/updates/metr-anthropic-assessments/",
        "/updates/openai-eim1-goal-drift/",
        "/updates/suleyman-ai-oversight-december-30/",
    ];
    for path in updates {
        let body = app.get(path).await.assert_ok().text();
        let start = body.find("<main id=\"main\">").expect("main content");
        let end = body.find("</main>").expect("end of main content");
        let main = &body[start..end];
        assert_eq!(
            main.matches(link).count(),
            1,
            "{path} should link back to all updates"
        );
        let link_at = main.find(link).unwrap();
        let actions_at = main
            .find("<div class=\"editorial-actions\">")
            .expect("editorial actions");
        assert!(
            link_at < actions_at,
            "{path} back link should precede editorial actions"
        );
    }
    let others = [
        "/about/",
        "/contribute/",
        "/corrections/",
        "/",
        "/human-oversight/",
        "/on-the-record/",
        "/prevent-extinction/",
        "/privacy/",
        "/share/",
        "/sources/",
        "/updates/",
        "/videos/",
        "/what-is-rsi/",
    ];
    for path in others {
        let body = app.get(path).await.assert_ok().text();
        assert!(
            !body.contains("← All updates"),
            "{path} should not show the updates back link"
        );
    }
    for path in ["/does-not-exist", "/404/"] {
        let body = app.get(path).await.assert_not_found().text();
        assert!(
            !body.contains("← All updates"),
            "{path} should not show the updates back link"
        );
    }
}

#[laravel::test]
async fn january_1_additions_stay_within_their_sources(app: Application) {
    app.get("/updates/ai-oversight-january-1/")
        .await
        .assert_ok()
        .assert_see("Five governors propose AI oversight framework as New York and Illinois laws take effect")
        .assert_see("Five Democratic governors published a joint AI framework on December 30, 2026. New York’s RAISE Act and Illinois’s AI Safety Measures Act took effect on January 1, 2027.")
        .assert_see("Third, humans must remain in control. AI companies are racing to develop a capability known as recursive self-improvement, which would enable AI to construct models without supervision. Humans must keep their hands on the steering wheel. That requires oversight into companies’ attempts to automate development and the authority to stop them from cutting humans out of the process. Letting technology build itself is too big a decision for any one company to make on its own.")
        .assert_see("There should be “kill procedures” so governments can order AI companies to immediately shut down rogue systems that are threatening people’s lives.")
        .assert_see("This is an op-ed presenting a proposed policy framework. It is not law, and it does not itself impose requirements on AI companies.")
        .assert_see("New York’s")
        .assert_see_html(">RAISE Act</a> took effect on January 1, 2027.")
        .assert_see("also took effect on January 1, 2027")
        .assert_see("The independent-audit duty begins January 1, 2028, or 90 days after a developer first qualifies as a large frontier developer, whichever is later.")
        .assert_see("As checked on January 1, 2027")
        .assert_see("On December 30, 2026, the Machine Intelligence Research Institute filed Document 43, a motion for leave to file an amicus brief")
        .assert_see("responses to that motion are due by January 13, 2027")
        .assert_see("Document 46 as “Extension of Time to File Response/Reply”")
        .assert_see("the public entry does not say which filing the extension concerns or give a new date.")
        .assert_see_html("href=\"https://www.nj.gov/governor/news/2026/20261230a.shtml\"")
        .assert_see_html("href=\"https://www.washingtonpost.com/opinions/2026/12/30/five-democratic-governors-rein-ai-before-its-too-late/\"")
        .assert_see_html("href=\"https://www.governor.ny.gov/news/governor-hochul-announces-new-policies-taking-effect-2027-protect-new-yorkers-against-online\"")
        .assert_see_html("href=\"https://iemaohs.illinois.gov/hs/ai-safety-measures-act.html\"")
        .assert_see_html("href=\"https://www.nysenate.gov/legislation/laws/GBS/A44-B\"")
        .assert_see_html("href=\"https://www.ilga.gov/documents/legislation/PublicActs/104/104-0538.htm\"")
        .assert_see_html("href=\"https://gov-pritzker-newsroom.prezly.com/gov-pritzker-signs-nation-leading-artificial-intelligence-safety-law\"")
        .assert_see_html("href=\"https://www.courtlistener.com/docket/75520540/state-of-rhode-island-v-openai-foundation/\"")
        .assert_see_html("href=\"/updates/four-states-ai-lawsuit/\"")
        .assert_see_html("href=\"/human-oversight/\"")
        .assert_dont_see("READY")
        .assert_dont_see("source:")
        .assert_dont_see("editorial note")
        .assert_dont_see("verified by")
        .assert_dont_see("H.R. 11453")
        .assert_dont_see("Frontier Model Forum");
    app.get("/on-the-record/")
        .await
        .assert_ok()
        .assert_see("Third, humans must remain in control. AI companies are racing to develop a capability known as recursive self-improvement, which would enable AI to construct models without supervision. Humans must keep their hands on the steering wheel. That requires oversight into companies’ attempts to automate development and the authority to stop them from cutting humans out of the process. Letting technology build itself is too big a decision for any one company to make on its own.")
        .assert_see("Mikie Sherrill, Josh Shapiro, Matt Meyer, Abigail Spanberger and Wes Moore")
        .assert_see("Governors of New Jersey, Pennsylvania, Delaware, Virginia and Maryland")
        .assert_see("December 30, 2026")
        .assert_see_html("id=\"five-governors-rsi-2026-12-30\"");
    app.get("/sources/")
        .await
        .assert_ok()
        .assert_see("Governor Sherrill Announces Joint Effort on AI Safety with Other Governors")
        .assert_see("Office of the Governor of New Jersey")
        .assert_see_html("id=\"nj-five-governors-ai-op-ed-2026-12-30\"")
        .assert_see("Five Democratic governors: Rein in AI before it’s too late")
        .assert_see("The Washington Post")
        .assert_see_html("id=\"wapo-five-governors-ai-op-ed-2026-12-30\"")
        .assert_see("Governor Hochul Announces New Policies Taking Effect in 2027 to Protect New Yorkers Against Online Harms, Put Money Back in Pockets and Protect Workers")
        .assert_see("Office of the Governor of New York")
        .assert_see_html("id=\"ny-hochul-raise-act-2026-12-31\"")
        .assert_see("Artificial Intelligence Safety Measures Program")
        .assert_see("Illinois Emergency Management Agency and Office of Homeland Security")
        .assert_see_html("id=\"il-ai-safety-measures-program\"");
    app.get("/human-oversight/")
        .await
        .assert_ok()
        .assert_see("was signed July 6, 2026, and took effect January 1, 2027, under Section 99")
        .assert_see("Article 44-B of the General Business Law, took effect on January 1, 2027")
        .assert_see("The op-ed presents a proposed framework, not law.")
        .assert_see_html("href=\"/updates/ai-oversight-january-1/\"")
        .assert_dont_see("takes effect January 1, 2027")
        .assert_dont_see("shows an effective date of January 1, 2027")
        .assert_dont_see("Check them again monthly");
    app.get("/updates/four-states-ai-lawsuit/")
        .await
        .assert_ok()
        .assert_see("As checked on January 1, 2027")
        .assert_see("lists no ruling on the claims or on the requested injunctions")
        .assert_see("responses to that motion are due by January 13, 2027")
        .assert_see("Document 46 as “Extension of Time to File Response/Reply”")
        .assert_dont_see("As checked on December 20, 2026")
        .assert_dont_see("the docket was last updated December 17, 2026");
    app.get("/updates/")
        .await
        .assert_ok()
        .assert_see("Five governors propose AI oversight framework as New York and Illinois laws take effect")
        .assert_see_html("href=\"&#x2f;updates&#x2f;ai-oversight-january-1&#x2f;\"")
        .assert_see_html("Last reviewed <time datetime=\"2027-01-01\">Jan 1, 2027</time>");
    for path in ["/feed.xml", "/sitemap.xml"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_see("https://aihope.fyi/updates/ai-oversight-january-1/");
    }
}
