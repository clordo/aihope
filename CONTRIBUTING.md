# Contribute to ai hope

Spot an error? Open a [correction issue](https://github.com/clordo/aihope/issues/new?template=factual-correction.yml).
Quote the passage, link the original source and explain the change. Do not put
private information in an issue. Read [SOURCE_POLICY.md](SOURCE_POLICY.md) and
[RIGHTS.md](RIGHTS.md) before submitting material.

## Change text in GitHub

Select **Edit this page** on a site page, edit its Markdown and submit a pull
request. The YAML between `---` lines describes the record. Keep its ID stable.
New contributors can use [GitHub’s contribution guide](https://docs.github.com/en/get-started/exploring-projects-on-github/contributing-to-a-project).

Every page, source, claim, statement, event, petition, video and poster is a
separate Markdown file under `content/`. Navigation, labels and signup settings
live in `content/site/settings.md`. Templates contain layout; site copy
belongs in Markdown. Set `published: false` to keep a draft out of site output.

Copy an existing record of the same kind, or an example in `examples/content/`.
Adding a quote or event requires one Markdown file when its source already
exists. Otherwise add a source record first. Connect records with stable IDs.

## Required metadata

- All records: unique lowercase `id`, `kind`, `title`, `published` boolean.
- Published records: `checked` in YYYY-MM-DD format.
- Pages: unique `path` beginning and ending with `/`, plus `description`.
  Optional `video`, `claim` and `update` fields reference a published video,
  claim body or related page by ID. Keep the review date on an update page
  in sync with the claim it displays.
- Sources: HTTPS `url`, `publisher`, `date_note`, `topic` and `source_type`.
  Use an existing topic when it fits. Identify the kind of evidence, such
  as research, reporting, a forecast scenario or a company statement.
- Claims/statements/events/petitions/videos: a nonempty `sources` list of source IDs.
- Statements: `speaker`, `organization`, `source_date`, `excerpt`, `topic`.
  Matching topic and speaker names are grouped automatically.
- Events: ISO `start` and `end` with offsets, IANA `timezone`, `organizer`,
  `location`, HTTPS `url`, `status: scheduled` or `cancelled`. Offsets must match
  the named zone. The build calculates display times, duration and calendar
  files from these dates. Keep cancelled listings with a label.
- Petitions: actual `ask`, `organizer`, HTTPS `url`.
  Optional `eligibility` only for a real, specific signing restriction.
  Optional `eligibility_display` for a shorter homepage form of that
  restriction; keep the full wording in `eligibility`. Optional `status`
  only when it says something specific, such as a historical date. Leave
  those fields out when the only available wording is generic organizer
  boilerplate. Add a concise `summary` for a long ask. Use `historical: true`
  to move an old letter out of the campaign list.
- Videos: 11-character `youtube_id`, matching watch `url`, `publisher`.
- Posters: `initials`, `alt`, `rights`, local `preview`, and a `downloads` list
  containing each file’s `url`, `label`, and `dimensions`.

Use `[a clear source title](source:source-id)` in Markdown. A correction to
the source URL updates every reference at the next build. Link pages with
absolute paths such as `/what-is-rsi/`. Use `{{repository}}` for repo links.
Public artwork belongs in `public/media/`. Raw player/script embeds are rejected;
use a video record. Rendered Markdown is sanitized before layout rendering.

## Run checks

Install rustup and a C toolchain, then run:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

`cargo build --locked` compiles and validates content. Errors name the file and
the missing field, source, asset or link. Drafts do not bypass ID uniqueness.
CI runs these checks with read-only repository permissions and no production
secrets. A pull request does not publish itself.

## Review before merging

Check meaning as carefully as spelling. Provide original sources, surrounding
quote context, rights for new assets and a screenshot or preview for design
changes. Explain policy uncertainty and preserve differences between conditional positions, personal statements and corporate policy.

Material factual corrections need a dated entry in `content/pages/corrections.md`
describing what changed and why. Ordinary copy edits stay in Git history.
Recheck event organizers weekly and quote/bill status monthly, especially around
congressional transitions. `SITE_BUILD_DATE` controls build-time event archiving;
the browser also moves ended events to the archive at view time.
