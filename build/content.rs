use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDate};
use minijinja::{Environment, context};
use pulldown_cmark::{Event, Options, Parser, Tag, html};
use serde::Serialize;
use serde_json::{Value, json};

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Serialize)]
pub struct Record {
    pub file: String,
    pub data: Value,
    pub html: String,
    #[serde(skip)]
    body: String,
}

fn error(file: &str, message: impl std::fmt::Display) -> String {
    format!("{file}: {message}")
}

pub fn parse(file: &str, text: &str) -> Result<Record> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let Some(rest) = text.strip_prefix("---\n") else {
        return Err(error(
            file,
            "start the file with YAML front matter between --- lines",
        ));
    };
    let Some((yaml, body)) = rest.split_once("\n---\n") else {
        return Err(error(file, "close YAML front matter with a --- line"));
    };
    let data: Value = serde_yaml::from_str(yaml).map_err(|e| error(file, e))?;
    let record = Record {
        file: file.to_owned(),
        data,
        html: String::new(),
        body: body.to_owned(),
    };
    for field in ["id", "kind", "title"] {
        required(&record, field)?;
    }
    if !record.data["published"].is_boolean() {
        return Err(error(file, "set published: true or published: false"));
    }
    if !required(&record, "id")?
        .bytes()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(error(
            file,
            "id must contain only lowercase letters, numbers and hyphens",
        ));
    }
    Ok(record)
}

fn required<'a>(record: &'a Record, key: &str) -> Result<&'a str> {
    record.data[key]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| error(&record.file, format!("add a nonempty {key} field")))
}

fn optional_text(record: &Record, key: &str) -> Result<()> {
    if record.data.get(key).is_none() {
        return Ok(());
    }
    required(record, key).map(|_| ()).map_err(|_| {
        error(
            &record.file,
            format!("{key} must be a nonempty string when present"),
        )
    })
}

fn strings<'a>(record: &'a Record, key: &str) -> Result<Vec<&'a str>> {
    record.data[key]
        .as_array()
        .ok_or_else(|| error(&record.file, format!("{key} must be a YAML list")))?
        .iter()
        .map(|v| {
            v.as_str()
                .ok_or_else(|| error(&record.file, format!("{key} entries must be strings")))
        })
        .collect()
}

fn published(record: &Record) -> bool {
    record.data["published"] == true
}

fn files(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut result = Vec::new();
    for entry in fs::read_dir(directory).map_err(|e| error(&directory.display().to_string(), e))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            result.extend(files(&path)?);
        } else if path.extension().is_some_and(|s| s == "md") {
            result.push(path);
        }
    }
    result.sort();
    Ok(result)
}

pub fn validate_url(file: &str, url: &str) -> Result<()> {
    if url.starts_with("https://")
        && url.len() > 8
        && !url
            .chars()
            .any(|c| c.is_whitespace() || c == '"' || c == '<')
    {
        return Ok(());
    }
    Err(error(
        file,
        format!("use a complete https:// URL instead of {url:?}"),
    ))
}

fn share_metadata_url(file: &str, url: String) -> Result<String> {
    validate_url(file, &url)?;
    if url
        .chars()
        .any(|c| matches!(c, '\'' | '>' | '`' | '\\') || c.is_control())
    {
        return Err(error(
            file,
            format!("use a complete https:// URL instead of {url:?}"),
        ));
    }
    Ok(url)
}

fn asset(root: &Path, record: &Record, url: &str) -> Result<()> {
    if !url.starts_with("/media/")
        || url.contains("..")
        || url.contains('\\')
        || !root.join("public").join(&url[1..]).is_file()
    {
        return Err(error(
            &record.file,
            format!("missing or unsafe asset {url}; add the file under public/media/"),
        ));
    }
    Ok(())
}

pub fn validate(records: &BTreeMap<String, Record>, root: &Path) -> Result<()> {
    let mut routes = BTreeSet::new();
    for record in records.values().filter(|r| published(r)) {
        let kind = required(record, "kind")?;
        if ![
            "settings",
            "page",
            "source",
            "claim",
            "statement",
            "event",
            "petition",
            "video",
            "poster",
        ]
        .contains(&kind)
        {
            return Err(error(&record.file, format!("unknown kind {kind}")));
        }
        if kind == "settings" {
            continue;
        }
        NaiveDate::parse_from_str(required(record, "checked")?, "%Y-%m-%d").map_err(|_| {
            error(
                &record.file,
                "checked must be a real date in YYYY-MM-DD format",
            )
        })?;
        if kind == "page" {
            let path = required(record, "path")?;
            if !path.starts_with('/')
                || !path.ends_with('/')
                || path.contains("..")
                || path.contains(['?', '#', '\\'])
            {
                return Err(error(
                    &record.file,
                    "page path must start and end with /, with no query, fragment or parent segments",
                ));
            }
            if !routes.insert(path) {
                return Err(error(
                    &record.file,
                    format!("duplicate page path {path}; choose a unique path"),
                ));
            }
            required(record, "description")?;
        }
        if kind == "source" {
            validate_url(&record.file, required(record, "url")?)?;
            required(record, "publisher")?;
            required(record, "date_note")?;
            required(record, "topic")?;
            required(record, "source_type")?;
        } else if ["claim", "statement", "event", "petition", "video"].contains(&kind)
            && strings(record, "sources")?.is_empty()
        {
            return Err(error(&record.file, "add at least one source ID"));
        }
        if let Some(ids) = record.data["sources"].as_array() {
            for id in ids {
                let id = id
                    .as_str()
                    .ok_or_else(|| error(&record.file, "source IDs must be strings"))?;
                if !records
                    .get(id)
                    .is_some_and(|r| published(r) && r.data["kind"] == "source")
                {
                    return Err(error(
                        &record.file,
                        format!("unknown source {id}; add a published source record"),
                    ));
                }
            }
        }
        for (key, target) in [("video", "video"), ("claim", "claim"), ("update", "page")] {
            if record.data.get(key).is_none() {
                continue;
            }
            let id = required(record, key)?;
            if !records
                .get(id)
                .is_some_and(|r| published(r) && r.data["kind"] == target)
            {
                return Err(error(
                    &record.file,
                    format!("unknown {key} {id}; add its published record"),
                ));
            }
        }
        if kind == "statement" {
            for key in ["speaker", "organization", "source_date", "excerpt", "topic"] {
                required(record, key)?;
            }
        }
        if kind == "video" {
            let id = required(record, "youtube_id")?;
            if id.len() != 11
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
            {
                return Err(error(
                    &record.file,
                    "youtube_id must be the 11-character YouTube video ID",
                ));
            }
            if required(record, "url")? != format!("https://www.youtube.com/watch?v={id}") {
                return Err(error(
                    &record.file,
                    "url must be the YouTube watch URL for youtube_id",
                ));
            }
            required(record, "publisher")?;
        }
        if kind == "event" {
            let start = DateTime::parse_from_rfc3339(required(record, "start")?).map_err(|_| {
                error(
                    &record.file,
                    "start must include an ISO date, time and UTC offset",
                )
            })?;
            let end = DateTime::parse_from_rfc3339(required(record, "end")?).map_err(|_| {
                error(
                    &record.file,
                    "end must include an ISO date, time and UTC offset",
                )
            })?;
            if end <= start {
                return Err(error(&record.file, "end must be after start"));
            }
            let zone: chrono_tz::Tz = required(record, "timezone")?.parse().map_err(|_| {
                error(
                    &record.file,
                    "timezone must be an IANA name such as Europe/London",
                )
            })?;
            for time in [start, end] {
                if time.with_timezone(&zone).format("%:z").to_string()
                    != time.format("%:z").to_string()
                {
                    return Err(error(
                        &record.file,
                        "start/end UTC offset must match timezone on that date",
                    ));
                }
            }
            for key in ["organizer", "location", "status"] {
                required(record, key)?;
            }
            if !["scheduled", "cancelled"].contains(&required(record, "status")?) {
                return Err(error(&record.file, "status must be scheduled or cancelled"));
            }
            validate_url(&record.file, required(record, "url")?)?;
        }
        if kind == "petition" {
            for key in ["organizer", "ask"] {
                required(record, key)?;
            }
            for key in ["eligibility", "eligibility_display", "status"] {
                optional_text(record, key)?;
            }
            if record.data.get("eligibility_display").is_some() {
                required(record, "eligibility")?;
            }
            validate_url(&record.file, required(record, "url")?)?;
            if let Some(value) = record.data.get("historical")
                && !value.is_boolean()
            {
                return Err(error(&record.file, "set historical: true or false"));
            }
        }
        if kind == "poster" {
            for key in ["initials", "alt", "rights", "caption"] {
                required(record, key)?;
            }
            asset(root, record, required(record, "preview")?)?;
            for download in record.data["downloads"].as_array().ok_or_else(|| {
                error(
                    &record.file,
                    "add a downloads list with url, label and dimensions",
                )
            })? {
                let url = download["url"]
                    .as_str()
                    .ok_or_else(|| error(&record.file, "each download needs a url"))?;
                asset(root, record, url)?;
                for key in ["label", "dimensions"] {
                    if download[key].as_str().is_none() {
                        return Err(error(&record.file, format!("each download needs {key}")));
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn render_markdown(record: &Record, records: &BTreeMap<String, Record>) -> Result<String> {
    let repository = records
        .get("settings")
        .and_then(|r| r.data["repository"].as_str())
        .unwrap_or("https://github.com/clordo/aihope");
    let body = record.body.replace("{{repository}}", repository);
    let parser = Parser::new_ext(
        &body,
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
    );
    let mut events = Vec::new();
    for event in parser {
        if let Event::Html(markup) | Event::InlineHtml(markup) = &event {
            let lower = markup.to_ascii_lowercase();
            if ["<iframe", "<script", "<object", "<embed"]
                .iter()
                .any(|tag| lower.contains(tag))
            {
                return Err(error(
                    &record.file,
                    "unsafe embed; use a video record instead of raw players or scripts",
                ));
            }
        }
        if let Event::Start(Tag::Link { dest_url, .. }) = &event
            && let Some(id) = dest_url.strip_prefix("source:")
        {
            let source = records
                .get(id)
                .filter(|r| published(r) && r.data["kind"] == "source")
                .ok_or_else(|| error(&record.file, format!("unknown source link {id}")))?;
            if let Event::Start(Tag::Link {
                link_type,
                title,
                id: link_id,
                ..
            }) = event
            {
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: required(source, "url")?.to_owned().into(),
                    title,
                    id: link_id,
                }));
                continue;
            }
        }
        events.push(event);
    }
    let mut html = String::new();
    html::push_html(&mut html, events.into_iter());
    Ok(ammonia::clean(&html))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

// RFC 5545 uses CRLF and folds long lines at 75 octets, between UTF-8 characters.
fn calendar(event: &Value) -> String {
    let text = |key: &str| {
        event[key]
            .as_str()
            .unwrap()
            .replace('\\', "\\\\")
            .replace(',', "\\,")
            .replace(';', "\\;")
            .replace("\r\n", "\n")
            .replace(['\r', '\n'], "\\n")
    };
    let utc = |key: &str| {
        DateTime::parse_from_rfc3339(event[key].as_str().unwrap())
            .unwrap()
            .to_utc()
            .format("%Y%m%dT%H%M%SZ")
            .to_string()
    };
    let url = event["url"].as_str().unwrap();
    let mut result = String::new();
    for line in [
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        "PRODID:-//aihope.fyi//Events//EN".to_owned(),
        "BEGIN:VEVENT".to_owned(),
        format!("UID:{}@aihope.fyi", text("id")),
        format!("DTSTAMP:{}T000000Z", text("checked").replace('-', "")),
        format!("DTSTART:{}", utc("start")),
        format!("DTEND:{}", utc("end")),
        format!("SUMMARY:{}", text("title")),
        format!("LOCATION:{}", text("location")),
        format!("DESCRIPTION:{}\\n{}", text("organizer"), text("url")),
        format!("URL:{url}"),
        "END:VEVENT".to_owned(),
        "END:VCALENDAR".to_owned(),
    ] {
        let mut width = 0;
        for ch in line.chars() {
            if width + ch.len_utf8() > 75 {
                result.push_str("\r\n ");
                width = 1;
            }
            width += ch.len_utf8();
            result.push(ch);
        }
        result.push_str("\r\n");
    }
    result
}

fn check_links(file: &str, text: &str, routes: &BTreeSet<String>, root: &Path) -> Result<()> {
    for attribute in ["href=\"", "src=\""] {
        for part in text.split(attribute).skip(1) {
            let encoded = part.split('"').next().unwrap_or_default();
            let decoded = html_escape::decode_html_entities(encoded);
            let url = decoded.as_ref();
            let path = url.split(['#', '?']).next().unwrap_or_default();
            if path.starts_with("//")
                || path.starts_with("javascript:")
                || path.starts_with("data:")
            {
                return Err(error(file, format!("unsafe link {url}")));
            }
            if path.starts_with('/')
                && !routes.contains(path)
                && !root.join("public").join(&path[1..]).is_file()
            {
                return Err(error(
                    file,
                    format!("broken internal link {url}; add the target page or asset"),
                ));
            }
        }
    }
    Ok(())
}

pub fn build(root: &Path, output: &Path, date: &str, noindex: bool) -> Result<()> {
    let today = NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| "SITE_BUILD_DATE must be YYYY-MM-DD".to_owned())?;
    let mut records = BTreeMap::new();
    for path in files(&root.join("content"))? {
        let text = fs::read_to_string(&path).map_err(|e| error(&path.display().to_string(), e))?;
        let record = parse(
            &path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string(),
            &text,
        )?;
        let id = required(&record, "id")?.to_owned();
        if records.insert(id.clone(), record).is_some() {
            return Err(format!(
                "{}: duplicate id {id}; choose a unique ID",
                path.display()
            ));
        }
    }
    validate(&records, root)?;
    let settings_record = records
        .get("settings")
        .ok_or("content/site/settings.md: add the settings record")?;
    for key in ["repository", "branch", "url", "name", "wordmark"] {
        required(settings_record, key)?;
    }
    let original = records.clone();
    for record in records.values_mut().filter(|r| published(r)) {
        record.html = render_markdown(record, &original)?;
        if record.data["kind"] == "page"
            && let Some(after) = record.data["after"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
        {
            let mut after_record = record.clone();
            after_record.body = after.to_owned();
            record.data["after_html"] = json!(render_markdown(&after_record, &original)?);
        }
        if record.data["kind"] != "settings" {
            let reviewed =
                NaiveDate::parse_from_str(required(record, "checked")?, "%Y-%m-%d").unwrap();
            record.data["review_date"] = json!(reviewed.format("%b %-d, %Y").to_string());
        }
        let source_ids = record.data["sources"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        record.data["source_records"] = json!(
            source_ids
                .iter()
                .filter_map(|id| records_source(&original, id))
                .collect::<Vec<_>>()
        );
        if record.data["kind"] == "poster" {
            for item in record.data["downloads"].as_array_mut().unwrap() {
                let path = root
                    .join("public")
                    .join(item["url"].as_str().unwrap().trim_start_matches('/'));
                item["bytes"] = json!(fs::metadata(&path).map_err(|e| e.to_string())?.len());
            }
        }
        if record.data["kind"] == "event" {
            let start =
                DateTime::parse_from_rfc3339(record.data["start"].as_str().unwrap()).unwrap();
            let end = DateTime::parse_from_rfc3339(record.data["end"].as_str().unwrap()).unwrap();
            record.data["archived"] = json!(end.to_utc().date_naive() < today);
            record.data["minutes"] = json!((end - start).num_minutes());
            record.data["calendar"] =
                if record.data["status"] == "scheduled" && record.data["archived"] == false {
                    json!(format!("/events/{}.ics", required(record, "id")?))
                } else {
                    Value::Null
                };
            let zone: chrono_tz::Tz = record.data["timezone"].as_str().unwrap().parse().unwrap();
            let new_york = start.with_timezone(&chrono_tz::America::New_York);
            let local = start.with_timezone(&zone);
            let mut display = new_york
                .format("%b %-d, %Y · %-I:%M %P New\u{00a0}York")
                .to_string();
            if zone != chrono_tz::America::New_York {
                let format = if new_york.date_naive() == local.date_naive() {
                    "%H:%M"
                } else {
                    "%b %-d, %Y · %H:%M"
                };
                let city = zone
                    .name()
                    .rsplit('/')
                    .next()
                    .unwrap()
                    .replace('_', "\u{00a0}");
                display.push_str(&format!(" / {}\u{00a0}{city}", local.format(format)));
            }
            record.data["time_display"] = json!(display);
        }
        let site = &original.get("settings").ok_or("add settings record")?.data;
        record.data["edit_url"] = json!(format!(
            "{}/edit/{}/{}",
            site["repository"].as_str().unwrap(),
            site["branch"].as_str().unwrap(),
            record.file.trim_start_matches("./")
        ));
        record.data["update_article"] = json!(
            record.data["kind"] == "page"
                && record.data["path"]
                    .as_str()
                    .is_some_and(is_update_article_path)
        );
    }
    let newest_update_article = records
        .values()
        .filter(|record| published(record) && record.data["kind"] == "page")
        .filter(|page| {
            page.data["path"]
                .as_str()
                .is_some_and(is_update_article_path)
        })
        .map(checked_of)
        .max()
        .unwrap_or("")
        .to_owned();
    let display_dates: Vec<(String, String)> = records
        .values()
        .filter(|record| published(record) && record.data["kind"] == "page")
        .map(|page| {
            let id = page.data["id"].as_str().unwrap_or_default().to_owned();
            let modified = if page.data["path"] == "/updates/" {
                newest_checked([checked_of(page), newest_update_article.as_str()])
            } else {
                checked_of(page).to_owned()
            };
            (id, modified)
        })
        .collect();
    for (id, modified) in display_dates {
        if let Some(record) = records.get_mut(&id) {
            let reviewed = NaiveDate::parse_from_str(&modified, "%Y-%m-%d").unwrap();
            record.data["display_checked"] = json!(modified);
            record.data["display_review_date"] = json!(reviewed.format("%b %-d, %Y").to_string());
        }
    }
    let settings = records
        .get("settings")
        .ok_or("content/site/settings.md: add settings with id: settings")?;
    let site = &settings.data;
    let origin = site["url"]
        .as_str()
        .ok_or("settings: add the production url")?
        .trim_end_matches('/');
    validate_url(&settings.file, origin)?;
    let feed_url = share_metadata_url(&settings.file, format!("{origin}/feed.xml"))?;
    let social_image_url = share_metadata_url(
        &settings.file,
        format!("{origin}/media/social-card-1200x630.png"),
    )?;
    let repo = required(settings, "repository")?;
    validate_url(&settings.file, repo)?;
    if let Some(signup) = site["signup_url"].as_str().filter(|s| !s.is_empty()) {
        validate_url(&settings.file, signup)?;
    }
    let mut manifest = Vec::new();
    for (extension, content_type) in [
        ("css", "text/css; charset=utf-8"),
        ("js", "text/javascript; charset=utf-8"),
    ] {
        let file = format!("public/assets/site.{extension}");
        let body = fs::read_to_string(root.join(&file)).map_err(|e| error(&file, e))?;
        let mut hash = DefaultHasher::new();
        body.hash(&mut hash);
        manifest.push(json!({
            "path":format!("/assets/site-{:016x}.{extension}", hash.finish()),
            "body":body,
            "content_type":content_type
        }));
    }
    let stylesheet_url = manifest[0]["path"].as_str().unwrap().to_owned();
    let script_url = manifest[1]["path"].as_str().unwrap().to_owned();
    let mut environment = Environment::new();
    environment.set_loader(minijinja::path_loader(root.join("resources/views")));
    environment.set_undefined_behavior(minijinja::UndefinedBehavior::Strict);
    let pages: Vec<_> = records
        .values()
        .filter(|r| published(r) && r.data["kind"] == "page")
        .collect();
    let collection = |kind: &str| -> Vec<&Record> {
        records
            .values()
            .filter(|r| published(r) && r.data["kind"] == kind)
            .collect()
    };
    let statements = collection("statement");
    let sources = collection("source");
    let posters = collection("poster");
    let mut videos = collection("video");
    videos.sort_by_key(|record| record.data["order"].as_u64().unwrap_or(0));
    let petitions = collection("petition");
    let mut events = collection("event");
    events.sort_by_key(|r| r.data["start"].as_str().unwrap_or_default());
    let mut update_articles: Vec<&Record> = pages
        .iter()
        .copied()
        .filter(|page| {
            page.data["path"]
                .as_str()
                .is_some_and(is_update_article_path)
        })
        .collect();
    update_articles.sort_by(|a, b| {
        b.data["checked"]
            .as_str()
            .unwrap_or_default()
            .cmp(a.data["checked"].as_str().unwrap_or_default())
            .then_with(|| {
                a.data["path"]
                    .as_str()
                    .unwrap_or_default()
                    .cmp(b.data["path"].as_str().unwrap_or_default())
            })
    });
    let archived_events: Vec<_> = events
        .iter()
        .filter(|event| event.data["archived"] == true)
        .collect();
    for event in &events {
        if let Some(path) = event.data["calendar"].as_str() {
            manifest.push(json!({"path":path, "body":calendar(&event.data),
                "content_type":"text/calendar; charset=utf-8"}));
        }
    }
    let mut routes = BTreeSet::from([
        "/sitemap.xml".to_owned(),
        "/feed.xml".to_owned(),
        "/robots.txt".to_owned(),
        "/up".to_owned(),
    ]);
    for page in &pages {
        routes.insert(required(page, "path")?.to_owned());
    }
    for asset in &manifest {
        routes.insert(asset["path"].as_str().unwrap().to_owned());
    }
    for page in &pages {
        let path = required(page, "path")?;
        let modified = effective_checked(page, &records, &update_articles);
        let mut graph = vec![json!({"@type":"WebSite","name":site["name"],"url":origin})];
        if path != "/404/" {
            graph.push(json!({"@type":"WebPage","name":page.data["title"],"description":page.data["description"],"dateModified":modified,"url":format!("{origin}{path}")}));
            if path != "/" {
                graph.push(json!({"@type":"BreadcrumbList","itemListElement":[{"@type":"ListItem","position":1,"name":site["name"],"item":format!("{origin}/")},{"@type":"ListItem","position":2,"name":page.data["title"],"item":format!("{origin}{path}")}]}));
            }
        }
        if path == "/" {
            for event in &events {
                let data = &event.data;
                if data["archived"] == true {
                    continue;
                }
                graph.push(json!({
                    "@type":"Event", "name":data["title"], "url":data["url"],
                    "startDate":data["start"], "endDate":data["end"],
                    "eventStatus":if data["status"] == "cancelled" {"https://schema.org/EventCancelled"} else {"https://schema.org/EventScheduled"},
                    "eventAttendanceMode":if data["location"] == "Online" {"https://schema.org/OnlineEventAttendanceMode"} else {"https://schema.org/OfflineEventAttendanceMode"},
                    "organizer":{"@type":"Organization", "name":data["organizer"]},
                    "location":if data["location"] == "Online" {json!({"@type":"VirtualLocation", "url":data["url"]})} else {json!({"@type":"Place", "name":data["location"]})}
                }));
            }
        }
        let schema =
            serde_json::to_string(&json!({"@context":"https://schema.org","@graph":graph}))
                .unwrap()
                .replace('<', "\\u003c");
        let canonical = share_metadata_url(&page.file, format!("{origin}{path}"))?;
        let update_article = path.starts_with("/updates/") && path != "/updates/";
        let html = environment
            .get_template("page.html")
            .map_err(|e| e.to_string())?
            .render(context!(
                site => site, page => page, records => records, statements => statements,
                sources => sources, posters => posters, videos => videos, petitions => petitions,
                events => events, archived_events => archived_events, update_articles => update_articles,
                build_date => date, noindex => noindex, schema => schema,
                canonical => canonical, repository => repo, feed_url => feed_url,
                social_image_url => social_image_url, update_article => update_article,
                stylesheet_url => stylesheet_url, script_url => script_url
            ))
            .map_err(|e| error(&page.file, e))?;
        check_links(&page.file, &html, &routes, root)?;
        manifest.push(json!({"path":path,"body":html,"content_type":"text/html; charset=utf-8"}));
    }
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">",
    );
    for page in &pages {
        if page.data["path"] == "/404/" {
            continue;
        }
        let modified = effective_checked(page, &records, &update_articles);
        sitemap.push_str(&format!(
            "<url><loc>{}{}</loc><lastmod>{}</lastmod></url>",
            escape(origin),
            escape(page.data["path"].as_str().unwrap()),
            escape(&modified)
        ));
    }
    sitemap.push_str("</urlset>");
    manifest.push(json!({"path":"/sitemap.xml","body":sitemap,"content_type":"application/xml; charset=utf-8"}));
    let mut feed_pages: Vec<&Record> = pages
        .iter()
        .copied()
        .filter(|page| page.data["feed"] == true)
        .collect();
    feed_pages.sort_by(|a, b| {
        b.data["checked"]
            .as_str()
            .unwrap()
            .cmp(a.data["checked"].as_str().unwrap())
            .then_with(|| {
                is_update_article_path(b.data["path"].as_str().unwrap())
                    .cmp(&is_update_article_path(a.data["path"].as_str().unwrap()))
            })
            .then_with(|| {
                a.data["path"]
                    .as_str()
                    .unwrap()
                    .cmp(b.data["path"].as_str().unwrap())
            })
    });
    let mut feed = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\"><channel><title>{}</title><link>{}/</link><description>{}</description><atom:link href=\"{}/feed.xml\" rel=\"self\" type=\"application/rss+xml\"/><language>en</language>",
        escape(site["name"].as_str().unwrap()),
        escape(origin),
        escape(site["tagline"].as_str().unwrap()),
        escape(origin)
    );
    if let Some(page) = feed_pages.first() {
        let date = NaiveDate::parse_from_str(page.data["checked"].as_str().unwrap(), "%Y-%m-%d")
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .to_rfc2822();
        feed.push_str(&format!("<lastBuildDate>{date}</lastBuildDate>"));
    }
    for page in feed_pages {
        let url = format!("{origin}{}", page.data["path"].as_str().unwrap());
        let date = NaiveDate::parse_from_str(page.data["checked"].as_str().unwrap(), "%Y-%m-%d")
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .to_rfc2822();
        feed.push_str(&format!("<item><title>{}</title><link>{}</link><guid>{}</guid><pubDate>{}</pubDate><description>{}</description></item>", escape(page.data["title"].as_str().unwrap()), escape(&url), escape(&url), date, escape(page.data["description"].as_str().unwrap())));
    }
    feed.push_str("</channel></rss>");
    manifest.push(
        json!({"path":"/feed.xml","body":feed,"content_type":"application/rss+xml; charset=utf-8"}),
    );
    let robots = if noindex {
        "User-agent: *\nDisallow: /\n".to_owned()
    } else {
        format!("User-agent: *\nAllow: /\nSitemap: {origin}/sitemap.xml\n")
    };
    manifest.push(
        json!({"path":"/robots.txt","body":robots,"content_type":"text/plain; charset=utf-8"}),
    );
    fs::create_dir_all(output).map_err(|e| e.to_string())?;
    fs::write(
        output.join("site.json"),
        serde_json::to_string(&manifest).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    let summary: Vec<_> = manifest
        .iter()
        .map(|r| json!({"path":r["path"],"content_type":r["content_type"]}))
        .collect();
    fs::write(
        output.join("routes.json"),
        serde_json::to_string_pretty(&summary).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn records_source<'a>(records: &'a BTreeMap<String, Record>, id: &Value) -> Option<&'a Value> {
    records.get(id.as_str()?).map(|r| &r.data)
}

fn checked_of(record: &Record) -> &str {
    record.data["checked"].as_str().unwrap_or("")
}

fn is_update_article_path(path: &str) -> bool {
    path.starts_with("/updates/") && path != "/updates/"
}

fn newest_checked<'a>(dates: impl IntoIterator<Item = &'a str>) -> String {
    dates.into_iter().max().unwrap_or("").to_owned()
}

fn published_kind<'a>(
    records: &'a BTreeMap<String, Record>,
    kind: &'a str,
) -> impl Iterator<Item = &'a Record> {
    records
        .values()
        .filter(move |record| published(record) && record.data["kind"] == kind)
}

fn effective_checked(
    page: &Record,
    records: &BTreeMap<String, Record>,
    update_articles: &[&Record],
) -> String {
    let own = checked_of(page);
    match page.data["path"].as_str().unwrap_or("") {
        "/" => newest_checked(
            std::iter::once(own).chain(
                records
                    .values()
                    .filter(|record| published(record))
                    .map(checked_of),
            ),
        ),
        "/updates/" => newest_checked(
            std::iter::once(own).chain(update_articles.iter().copied().map(checked_of)),
        ),
        "/on-the-record/" => {
            let mut dates: Vec<&str> = std::iter::once(own)
                .chain(published_kind(records, "statement").map(checked_of))
                .collect();
            if let Some(id) = page.data.get("update").and_then(Value::as_str)
                && let Some(update) = records.get(id)
            {
                dates.push(checked_of(update));
            }
            newest_checked(dates)
        }
        "/videos/" => newest_checked(
            std::iter::once(own).chain(published_kind(records, "video").map(checked_of)),
        ),
        "/sources/" => newest_checked(
            std::iter::once(own).chain(published_kind(records, "source").map(checked_of)),
        ),
        "/share/" => newest_checked(
            std::iter::once(own).chain(published_kind(records, "poster").map(checked_of)),
        ),
        _ => own.to_owned(),
    }
}
