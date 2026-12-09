# aihope.fyi

An empty static-content site served by [Laravel for Rust](https://laravel.com/rust).
All pages and assets live in this repository. No database, Redis, Node.js, or
frontend build is required. The homepage contains only the site name.

## Run locally

Install [Rust with rustup](https://rustup.rs) and a C compiler/linker. The repo
pins Rust 1.99.0 and Laravel for Rust 0.3.0 (currently beta).

```sh
cp .env.example .env
cargo run --locked -- key:generate
cargo run --locked
```

Visit <http://localhost:3000>. Edit `resources/views/home.html` and refresh;
debug mode reloads templates automatically.

## Add content

- Keep HTML pages in `resources/views/`.
- Register pages in `src/routes/web.rs`, for example
  `route.view("/about", "about");` for `resources/views/about.html`.
- Put CSS, images, and other public files in `public/`. Files there are served
  at the corresponding URL, such as `/assets/site.css`.

Routes use the stateless routing group, so public pages don't start sessions or
set session cookies. Database, Redis, and Inertia features are disabled in
`Cargo.toml`. `/up` is the health endpoint; unknown URLs return 404.

## Check

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Deploy

```sh
cargo build --release --locked
```

Deploy `target/release/aihope`, `resources/views/`, and `public/`. Run the binary
from the directory containing those folders, or set `APP_BASE_PATH` to it.
Provide a writable `storage/` directory for framework runtime files.

Use the settings in `.env.example`, set `APP_ENV=production`,
`APP_DEBUG=false`, and `APP_URL=https://aihope.fyi`, and provide a fresh
`APP_KEY` generated with `./aihope key:generate --show`. Keep the key outside Git.
Set `SERVER_HOST` and `SERVER_PORT` for your host. Run `./aihope` under your
platform's process manager and terminate HTTPS at its reverse proxy.

No migrations, queue workers, or external data services are needed. Content
changes deploy with the repo; restart the server to reload production templates.
