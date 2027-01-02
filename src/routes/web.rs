use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    for (old, destination) in [
        ("/proposal", "/what-is-rsi/"),
        ("/faq", "/what-is-rsi/"),
        ("/learn", "/#watch"),
        ("/act", "/#get-involved"),
        ("/policy/sanders-casar", "/sources/#senate-text"),
        ("/posters", "/share/"),
    ] {
        route.permanent_redirect(old, destination);
    }
    route.get("/media/prevent-extinction.svg", async || {
        (
            [
                ("content-type", "image/svg+xml"),
                (
                    "content-disposition",
                    "attachment; filename=\"prevent-extinction.svg\"",
                ),
                (
                    "cache-control",
                    "public, max-age=86400, stale-while-revalidate=604800",
                ),
            ],
            include_bytes!("../../public/media/prevent-extinction.svg").as_slice(),
        )
    });
    route.get("/media/prevent-extinction-1080x1350.png", async || {
        (
            [
                ("content-type", "image/png"),
                (
                    "content-disposition",
                    "attachment; filename=\"prevent-extinction-1080x1350.png\"",
                ),
                (
                    "cache-control",
                    "public, max-age=86400, stale-while-revalidate=604800",
                ),
            ],
            include_bytes!("../../public/media/prevent-extinction-1080x1350.png").as_slice(),
        )
    });
    route.get("/media/social-card-1200x630.png", async || {
        (
            [
                ("content-type", "image/png"),
                (
                    "content-disposition",
                    "inline; filename=\"social-card-1200x630.png\"",
                ),
                (
                    "cache-control",
                    "public, max-age=86400, stale-while-revalidate=604800",
                ),
            ],
            include_bytes!("../../public/media/social-card-1200x630.png").as_slice(),
        )
    });
    route.get("/media/car-magnet.jpg", async || {
        (
            [
                ("content-type", "image/jpeg"),
                ("content-disposition", "inline; filename=\"car-magnet.jpg\""),
                (
                    "cache-control",
                    "public, max-age=86400, stale-while-revalidate=604800",
                ),
            ],
            include_bytes!("../../public/media/car-magnet.jpg").as_slice(),
        )
    });
    route.get("/media/car-magnet-prevent-extinction.jpg", async || {
        (
            [
                ("content-type", "image/jpeg"),
                (
                    "content-disposition",
                    "inline; filename=\"car-magnet-prevent-extinction.jpg\"",
                ),
            ],
            include_bytes!("../../public/media/car-magnet-prevent-extinction.jpg").as_slice(),
        )
    });
    route.get("/media/prevent-extinction-a4.pdf", async || {
        (
            [
                ("content-type", "application/pdf"),
                (
                    "content-disposition",
                    "attachment; filename=\"prevent-extinction-a4.pdf\"",
                ),
                (
                    "cache-control",
                    "public, max-age=86400, stale-while-revalidate=604800",
                ),
            ],
            include_bytes!("../../public/media/prevent-extinction-a4.pdf").as_slice(),
        )
    });
    let pages: Vec<serde_json::Value> =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/site.json")))
            .expect("validated site manifest");
    let mut not_found = String::new();
    for page in pages {
        let path = page["path"].as_str().unwrap();
        let body = page["body"].as_str().unwrap().to_owned();
        let content_type = page["content_type"].as_str().unwrap().to_owned();
        let cache_control = if path.starts_with("/assets/") {
            "public, max-age=31536000, immutable"
        } else if path == "/feed.xml" {
            "public, max-age=300"
        } else {
            "no-cache"
        };
        if path == "/404/" {
            not_found = body;
            continue;
        }
        route.get(path, move || {
            let body = body.clone();
            let content_type = content_type.clone();
            async move {
                (
                    [
                        ("content-type", content_type),
                        ("cache-control", cache_control.to_owned()),
                    ],
                    body,
                )
            }
        });
    }
    route.fallback(move || {
        let body = not_found.clone();
        async move { (StatusCode::NOT_FOUND, laravel::view::Html::raw(body)) }
    });
}
