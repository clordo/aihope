#[path = "build/content.rs"]
mod content;

fn main() {
    for path in ["content", "resources/views", "public", "build/content.rs"] {
        println!("cargo::rerun-if-changed={path}");
    }
    println!("cargo::rerun-if-env-changed=SITE_BUILD_DATE");
    println!("cargo::rerun-if-env-changed=SITE_NOINDEX");
    let date = std::env::var("SITE_BUILD_DATE")
        .unwrap_or_else(|_| chrono::Utc::now().format("%Y-%m-%d").to_string());
    if let Err(error) = content::build(
        std::path::Path::new("."),
        std::path::Path::new(&std::env::var("OUT_DIR").unwrap()),
        &date,
        std::env::var("SITE_NOINDEX").is_ok_and(|value| value == "true"),
    ) {
        panic!("Content validation failed: {error}");
    }
}
