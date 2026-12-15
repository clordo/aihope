# ai hope

A small educational site about recursive self-improvement and keeping humans
in control of AI, served by official [Laravel for Rust](https://laravel.com/rust).
The homepage features one video, reading links, campaigns, events and a
newsletter signup link. The full library lives at `/videos/`. Readers can
browse quotes by topic and speaker, or explore sources by topic and type.

## Run

Install rustup and a C compiler/linker. Rust 1.99.0, Laravel for Rust 0.3.0 and
all resolved dependencies are pinned. No database, Redis, Node.js, migration,
queue worker, login or persistent session is required.

```sh
cp .env.example .env
cargo run --locked -- key:generate
SITE_NOINDEX=true cargo run --locked
```

Visit <http://localhost:3000>. Markdown is compiled into the binary; rebuild
after editing content. The framework is beta; upgrades need an explicit review.

## Content and architecture

`content/` holds one Markdown/YAML record per page, source, claim, statement,
event, petition, video or poster. `content/site/settings.md` holds navigation,
UI copy, public repo URL, artist credit and the supplied Buttondown destination.
See [CONTRIBUTING.md](CONTRIBUTING.md) for the GitHub web-editor workflow.

`build/content.rs` validates metadata and references, sanitizes Markdown, renders
layout templates and writes immutable `site.json` and `routes.json` into Cargo’s
build output. The manifest, pages, sitemap, robots and RSS are embedded in the
binary. This is our build step, not a built-in framework static exporter.
`src/routes/web.rs` registers explicit GET/HEAD routes and an actual 404.
Laravel accepts either trailing-slash form; canonical URLs use the slash. Public assets are packaged separately.

The build rejects duplicate IDs/paths, missing fields/sources/assets, unsafe raw
embeds, invalid video IDs, event offsets inconsistent with IANA zones and broken
internal page/asset links. Drafts remain in Git but are omitted from output.
Events archive according to `SITE_BUILD_DATE` (UTC date at build time by default).
Scheduled upcoming events get downloadable iCalendar files at `/events/<id>.ics`.
The browser moves ended events into the archive and removes their calendar links.
Rebuild regularly to refresh the downloads and no-JavaScript listings.

Video previews use inline SVG. JavaScript turns each preview link into a
button that loads YouTube’s privacy-enhanced player on activation. Direct
watch links work with or without JavaScript. The homepage and RSI article
choose their video using the `video` field in the page record.

CSS and JavaScript are embedded at content-fingerprinted URLs. A change to either
file produces a new URL, avoiding stale browser or CDN styles after a deployment.
These assets are immutable; page responses require revalidation.

## Verify

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

The tests cover generated routes, content and metadata failure cases, source
resolution, sanitization, privacy behavior, drafts, poster assets and feeds.
CI uses read-only permissions and no production secrets. PR builds use
`SITE_NOINDEX=true`. Laravel Cloud deploys `main` through its GitHub connection;
GitHub Actions performs checks without deploying.

## Deploy and roll back

```sh
SITE_BUILD_DATE=$(date -u +%F) cargo build --release --locked
```

Deploy `target/release/aihope` with `public/`. Content and templates are already
in the binary. Use an immutable release directory and start the binary there,
or point `APP_BASE_PATH` at it. Nothing needs to write campaign content at runtime.
Logs go to stderr. Keep `.env` and keys outside Git.

Set `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL=https://aihope.fyi`,
`SERVER_HOST=0.0.0.0` and the port required by the host. Copy the memory/sync
driver settings from `.env.example`. Set `APP_KEY` through the host’s secrets
configuration if needed for future encrypted features. No database or Redis
endpoint is required. `/up` is the health endpoint. Clordo’s reverse proxy should
terminate TLS; domain routing and production deployment remain host tasks.

For a staging binary, build with `SITE_NOINDEX=true`. For production, unset that
variable or set it to false and rebuild. Never promote a noindex staging binary
without rebuilding. Switch releases atomically, check `/up`, the homepage and a
poster asset, and retain the previous binary plus matching `public/` directory
for rollback. No data migration is involved.

Production host validation allows `aihope.fyi`, `www.aihope.fyi`, and the
deployment address `aihope.laravel.cloud`. This lets the Cloud address work even
when `APP_URL` uses the preferred public domain. Add any future serving domains
to the explicit list in `src/app.rs`; unrelated hosts remain rejected with 400.

## Editorial and reuse status

The source policy and verification limits are in [SOURCE_POLICY.md](SOURCE_POLICY.md).
Tor Miller permits reuse, adaptation and sharing of the campaign artwork; please
credit aihope.fyi, with optional artist credit to Tor Miller at tormiller.net.
See [RIGHTS.md](RIGHTS.md). Other poster variants await approved originals.
The site expresses a preference for human oversight and links to independent
resources, petitions and events. It has no formal legislative proposal.

Developed & Hosted by [Clordo](https://clordo.com/).

## License

Code is under the [MIT License](LICENSE), copyright (c) 2026 Tor Miller.

Site prose and content — everything under `content/`, plus written docs that
are site copy — is under [Creative Commons Attribution 4.0 International
(CC BY 4.0)](LICENSE-CONTENT.md)
(<https://creativecommons.org/licenses/by/4.0/>).

Third-party material (quotes, embedded videos, linked sources, and third-party
images) stays under its owners' rights. Campaign artwork stays governed by
[RIGHTS.md](RIGHTS.md).
