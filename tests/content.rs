#[path = "../build/content.rs"]
mod content;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn copy_directory(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_directory(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

fn fixture() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for folder in ["content", "resources", "public"] {
        copy_directory(&root.join(folder), &directory.path().join(folder));
    }
    directory
}

fn compile(root: &Path, noindex: bool) -> Result<Vec<serde_json::Value>, String> {
    compile_on(root, noindex, "2026-12-09")
}

fn compile_on(root: &Path, noindex: bool, date: &str) -> Result<Vec<serde_json::Value>, String> {
    let output = root.join("output");
    content::build(root, &output, date, noindex)?;
    Ok(serde_json::from_str(&fs::read_to_string(output.join("site.json")).unwrap()).unwrap())
}

#[test]
fn event_downloads_handle_summer_time_and_calendar_escaping() {
    let root = fixture();
    let path = root.path().join("content/events/london-march.md");
    let location = format!("London, UK; {}", "é".repeat(60));
    let event = fs::read_to_string(&path)
        .unwrap()
        .replace("published: false", "published: true")
        .replace(
            "London, UK · confirm assembly point with organizer",
            &location,
        );
    fs::write(path, event).unwrap();
    let pages = compile(root.path(), false).unwrap();
    let download = pages
        .iter()
        .find(|r| r["path"] == "/events/london-march.ics")
        .unwrap();
    assert_eq!(download["content_type"], "text/calendar; charset=utf-8");
    let body = download["body"].as_str().unwrap();
    assert!(body.contains("DTSTART:20270410T110000Z\r\nDTEND:20270410T140000Z\r\n"));
    assert!(body.split("\r\n").all(|line| line.len() <= 75));
    assert!(
        body.replace("\r\n ", "")
            .contains(&format!("LOCATION:London\\, UK\\; {}", "é".repeat(60)))
    );
    let home = pages.iter().find(|r| r["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    assert!(html_escape::decode_html_entities(home).contains("/events/london-march.ics"));
    assert!(home.contains("180 min"));
    assert!(home.contains("data-no-events hidden"));
}

fn visible_text(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    text
}

fn homepage_jsonld_events(html: &str) -> Vec<serde_json::Value> {
    let marker = "<script type=\"application/ld+json\">";
    let start = html.find(marker).expect("homepage should include JSON-LD");
    let rest = &html[start + marker.len()..];
    let end = rest.find("</script>").expect("JSON-LD script should close");
    let document: serde_json::Value = serde_json::from_str(&rest[..end]).unwrap();
    document["@graph"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|node| node["@type"] == "Event")
        .cloned()
        .collect()
}

#[test]
fn archived_events_are_left_out_of_homepage_jsonld() {
    let root = fixture();
    let pages = compile_on(root.path(), false, "2026-12-16").unwrap();
    let home = pages.iter().find(|page| page["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    let events = homepage_jsonld_events(home);
    assert!(
        events
            .iter()
            .all(|event| event["name"] != "Ban RSI? — online meetup"),
        "{events:?}"
    );
    assert!(
        events
            .iter()
            .all(|event| event["name"] != "March Against AI Extinction 2027"),
        "{events:?}"
    );
    let london = events
        .iter()
        .find(|event| event["name"] == "March to Freeze AI — London")
        .expect("future event should stay in homepage JSON-LD");
    assert_eq!(london["eventStatus"], "https://schema.org/EventScheduled");
    let archived = home.split_once("data-archived").unwrap().1;
    assert!(archived.contains("Ban RSI? — online meetup"));
    assert!(!archived.contains("Add to calendar"));

    let path = root
        .path()
        .join("content/events/march-to-freeze-ai-london.md");
    let event = fs::read_to_string(&path)
        .unwrap()
        .replace("status: scheduled", "status: cancelled");
    fs::write(path, event).unwrap();
    let pages = compile_on(root.path(), false, "2026-12-16").unwrap();
    let home = pages.iter().find(|page| page["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    let events = homepage_jsonld_events(home);
    assert!(
        events
            .iter()
            .all(|event| event["name"] != "Ban RSI? — online meetup"),
        "{events:?}"
    );
    let london = events
        .iter()
        .find(|event| event["name"] == "March to Freeze AI — London")
        .expect("cancelled upcoming event should stay in homepage JSON-LD");
    assert_eq!(london["eventStatus"], "https://schema.org/EventCancelled");
}

#[test]
fn cancelled_and_past_events_have_no_calendar_downloads() {
    let root = fixture();
    let unpublished = compile_on(root.path(), false, "2026-12-16").unwrap();
    assert!(
        !unpublished
            .iter()
            .any(|page| page["path"] == "/events/london-march.ics")
    );
    let unpublished_home = unpublished.iter().find(|r| r["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    assert!(
        !html_escape::decode_html_entities(unpublished_home).contains("/events/london-march.ics")
    );
    assert!(!unpublished_home.contains("March Against AI Extinction 2027"));

    let path = root
        .path()
        .join("content/events/march-to-freeze-ai-london.md");
    let event = fs::read_to_string(&path)
        .unwrap()
        .replace("status: scheduled", "status: cancelled");
    fs::write(path, event).unwrap();
    let pages = compile_on(root.path(), false, "2026-12-16").unwrap();
    assert!(
        !pages
            .iter()
            .any(|page| page["path"] == "/events/march-to-freeze-ai-london.ics")
    );
    let home = pages.iter().find(|r| r["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    assert!(home.contains("Cancelled"));
    assert!(
        !html_escape::decode_html_entities(home).contains("/events/march-to-freeze-ai-london.ics")
    );
    let later = compile_on(root.path(), false, "2027-04-11").unwrap();
    let home = later.iter().find(|r| r["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    assert!(home.contains("data-no-events>No upcoming events listed."));
    assert!(!home.contains("data-archive hidden"));
    assert!(
        home.split_once("data-archived")
            .unwrap()
            .1
            .contains("London")
    );
}

#[test]
fn duplicate_ids_and_paths_name_the_editorial_problem() {
    let root = fixture();
    let page = root.path().join("content/pages/what-is-rsi.md");
    fs::copy(&page, root.path().join("content/pages/duplicate.md")).unwrap();
    let error = compile(root.path(), false).unwrap_err();
    assert!(error.contains("duplicate id what-is-rsi"), "{error}");
    fs::remove_file(root.path().join("content/pages/duplicate.md")).unwrap();
    let text = fs::read_to_string(&page)
        .unwrap()
        .replace("path: /what-is-rsi/", "path: /");
    fs::write(&page, text).unwrap();
    let error = compile(root.path(), false).unwrap_err();
    assert!(
        error.contains("duplicate page path /") && error.contains("what-is-rsi.md"),
        "{error}"
    );
}

#[test]
fn missing_sources_assets_and_invalid_event_zones_fail_the_build() {
    let root = fixture();
    let source = root.path().join("content/sources/microsoft-smith.md");
    let original = fs::read_to_string(&source).unwrap();
    fs::remove_file(&source).unwrap();
    let error = compile(root.path(), false).unwrap_err();
    assert!(error.contains("unknown source microsoft-smith"), "{error}");
    fs::write(source, original).unwrap();
    let event = root.path().join("content/events/ban-rsi-meetup.md");
    let original = fs::read_to_string(&event).unwrap();
    fs::write(&event, original.replace("Europe/London", "Not/AZone")).unwrap();
    let error = compile(root.path(), false).unwrap_err();
    assert!(error.contains("timezone must be an IANA name"), "{error}");
    fs::write(event, original).unwrap();
    fs::remove_file(root.path().join("public/media/prevent-extinction.svg")).unwrap();
    let error = compile(root.path(), false).unwrap_err();
    assert!(error.contains("missing or unsafe asset"), "{error}");
}

#[test]
fn source_links_are_resolved_and_markdown_is_sanitized() {
    let source = content::parse("source.md", "---\nid: evidence\nkind: source\ntitle: Evidence\npublished: true\nurl: https://example.org/corrected\n---\n\nOriginal source.\n").unwrap();
    let records = BTreeMap::from([("evidence".to_owned(), source)]);
    let page = content::parse("page.md", "---\nid: page\nkind: page\ntitle: Page\npublished: true\n---\n\n[Evidence](source:evidence)\n\n<img src=\"x\" onerror=\"alert(1)\">\n").unwrap();
    let html = content::render_markdown(&page, &records).unwrap();
    assert!(html.contains("https://example.org/corrected"));
    assert!(!html.contains("onerror"));
    let unsafe_page = content::parse("unsafe.md", "---\nid: unsafe\nkind: page\ntitle: Unsafe\npublished: true\n---\n\n<iframe src=\"https://example.org/\"></iframe>\n").unwrap();
    assert!(
        content::render_markdown(&unsafe_page, &records)
            .unwrap_err()
            .contains("unsafe embed")
    );
}

#[test]
fn broken_internal_links_are_reported_with_the_filename() {
    let root = fixture();
    let path = root.path().join("content/pages/about.md");
    let text = format!(
        "{}\n[Missing](/never-published/)\n",
        fs::read_to_string(&path).unwrap()
    );
    fs::write(path, text).unwrap();
    let error = compile(root.path(), false).unwrap_err();
    assert!(
        error.contains("about.md") && error.contains("broken internal link /never-published/"),
        "{error}"
    );
}

#[test]
fn drafts_are_excluded_and_preview_builds_are_noindex() {
    let root = fixture();
    fs::write(root.path().join("content/pages/draft.md"), "---\nid: secret-draft\nkind: page\ntitle: Secret draft\npublished: false\n---\n\nUnreleased text.\n").unwrap();
    let pages = compile(root.path(), true).unwrap();
    assert!(
        !serde_json::to_string(&pages)
            .unwrap()
            .contains("Unreleased text.")
    );
    let home = pages.iter().find(|r| r["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    assert!(home.contains("noindex, nofollow"));
    let robots = pages.iter().find(|r| r["path"] == "/robots.txt").unwrap()["body"]
        .as_str()
        .unwrap();
    assert!(robots.contains("Disallow: /"));
}

#[test]
fn petition_eligibility_and_status_are_optional_homepage_fields() {
    let root = fixture();
    let pages = compile(root.path(), false).unwrap();
    let home = pages.iter().find(|page| page["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    let decoded = html_escape::decode_html_entities(home);
    let visible = visible_text(&decoded);
    assert!(visible.contains("PauseAI US · Last reviewed"));
    assert!(
        visible.contains("Humans in Control Incorporated · U.S. residents only · Last reviewed")
    );
    assert!(visible.contains(
        "Future of Life Institute · Historical open letter · March 2023 · Last reviewed"
    ));
    assert!(visible.contains("Statement on Superintelligence"));
    assert!(!visible.contains("Statement on Superintelligence · Last reviewed"));
    assert!(decoded.contains("campaign-reviewed"));
    assert!(!decoded.contains("Signing details"));
    assert!(!decoded.contains("Letter details"));
    assert!(!decoded.contains("See the organizer’s signing requirements."));
    assert!(!decoded.contains("See the organizer’s current signing form and eligibility terms."));
    assert!(!decoded.contains("External petition; confirm availability with organizer"));
    assert!(!decoded.contains("External letter campaign; confirm availability with organizer"));
    assert!(!decoded.contains("External signing form; confirm availability with organizer"));
    assert!(!decoded.contains("U.S. residents (requires a U.S. home address"));

    let path = root.path().join("content/petitions/global-treaty.md");
    let original = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        original.replace(
            "organizer: PauseAI US\n",
            "organizer: PauseAI US\neligibility:\n",
        ),
    )
    .unwrap();
    let error = compile(root.path(), false).unwrap_err();
    assert!(
        error.contains("eligibility must be a nonempty string when present"),
        "{error}"
    );
    fs::write(&path, original).unwrap();

    let humans = root
        .path()
        .join("content/petitions/humans-in-control-stop-rsi.md");
    let humans_original = fs::read_to_string(&humans).unwrap();
    fs::write(
        &humans,
        humans_original.replace(
            "eligibility: U.S. residents (requires a U.S. home address to contact members of Congress).\n",
            "",
        ),
    )
    .unwrap();
    let error = compile(root.path(), false).unwrap_err();
    assert!(
        error.contains("add a nonempty eligibility field"),
        "{error}"
    );
}

#[test]
fn stylesheet_changes_get_new_urls_and_matching_embedded_content() {
    let root = fixture();
    let original = compile(root.path(), false).unwrap();
    let asset = original
        .iter()
        .find(|item| item["content_type"] == "text/css; charset=utf-8")
        .unwrap();
    let original_url = asset["path"].as_str().unwrap().to_owned();
    let path = root.path().join("public/assets/site.css");
    fs::write(
        &path,
        format!(
            "{}\n.youtube-cache-regression {{ display: block; }}\n",
            fs::read_to_string(&path).unwrap()
        ),
    )
    .unwrap();
    let updated = compile(root.path(), false).unwrap();
    let asset = updated
        .iter()
        .find(|item| item["content_type"] == "text/css; charset=utf-8")
        .unwrap();
    let updated_url = asset["path"].as_str().unwrap();
    assert_ne!(original_url, updated_url);
    assert!(
        asset["body"]
            .as_str()
            .unwrap()
            .contains(".youtube-cache-regression")
    );
    let home = updated.iter().find(|item| item["path"] == "/").unwrap()["body"]
        .as_str()
        .unwrap();
    let decoded = html_escape::decode_html_entities(home);
    assert!(decoded.contains(updated_url));
    assert!(!decoded.contains(&original_url));
}

#[test]
fn march_to_freeze_event_records_keep_organizer_wording_and_omit_counts() {
    let source = fs::read_to_string("content/sources/march-to-freeze-ai.md").unwrap();
    assert!(source.contains("We’ll announce the route nearer the day."));
    assert!(source.contains("A global treaty to pause frontier AI development"));
    assert!(source.contains("Implement a global, temporary pause on the training of the most powerful general AI systems, until we know how to build them safely and keep them under democratic control."));
    assert!(source.contains("We support California’s AB 1 and SB 27 as a starting point. They aren’t strong enough by themselves to stop the danger, but they would be real steps forward."));
    assert!(
        source
            .contains("This event will be family friendly, law-abiding and strictly non-violent.")
    );
    assert!(!source.contains("1,110"));
    assert!(!source.contains("already registered"));
    assert!(!source.contains("AB 1 would"));
    assert!(!source.contains("SB 27 would"));
    for (path, city) in [
        ("content/events/march-to-freeze-ai-sf.md", "San Francisco"),
        ("content/events/march-to-freeze-ai-london.md", "London"),
    ] {
        let text = fs::read_to_string(path).unwrap();
        assert!(text.contains(&format!("A third-party march in {city}.")));
        assert!(text.contains(
            "Consult the organizer for the assembly point, accessibility and registration updates."
        ));
        assert!(!text.contains("We’ll announce the route nearer the day."));
        assert!(!text.contains("A global treaty to pause frontier AI development"));
        assert!(!text.contains("1,110"));
        assert!(!text.contains("already registered"));
        assert!(!text.contains("AB 1 would"));
        assert!(!text.contains("SB 27 would"));
    }
    let sacramento = fs::read_to_string("content/events/freeze-ai-sacramento-rally.md").unwrap();
    assert!(sacramento.contains(
        "Sacramento Day of Action: Demonstration to Freeze AI at the Governor Inauguration & Vigil at the Governor's Mansion"
    ));
    assert!(sacramento.contains("start: '2027-01-04T11:00:00-08:00'"));
    assert!(sacramento.contains("end: '2027-01-04T18:30:00-08:00'"));
    assert!(sacramento.contains(
        "location: \"Sacramento Memorial Auditorium, 1515 J St, Sacramento, CA 95814 (demonstration on the sidewalk at the corner of 15th & J)\""
    ));
    assert!(sacramento.contains(
        "Isha Harris, Emily O'Keefe, March to Freeze AI, Sophia Stanzo and Stop The AI Race"
    ));
    assert!(sacramento.contains("11:00 AM to 2:00 PM"));
    assert!(sacramento.contains("corner of 15th & J"));
    assert!(sacramento.contains("Governor's Mansion, 1526 H St"));
    assert!(sacramento.contains("5:00 PM"));
    assert!(sacramento.contains("call a special legislative session and pass AB 1 and SB 27"));
    assert!(sacramento.contains("https://luma.com/earlybus"));
    assert!(sacramento.contains("https://luma.com/bus"));
    assert!(sacramento.contains(
        "Consult the organizer for the assembly point, accessibility and registration updates."
    ));
    assert!(!sacramento.contains("Joseph Miller"));
    assert!(!sacramento.contains("January 6, 2027"));
    assert!(!sacramento.contains("location to be announced"));
    assert!(!sacramento.contains("53 Going"));
    assert!(!sacramento.contains("6 Going"));
    assert!(!sacramento.contains("AB 1 would"));
    assert!(!sacramento.contains("SB 27 would"));
}
