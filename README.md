# auditmyvisitors

Local CLI reporting for Google Analytics 4 and Search Console.

`auditmyvisitors` helps website owners and small teams answer practical questions quickly:

- Where is traffic growing or falling?
- Which pages have search visibility but weak on-site performance?
- Which URLs look promising for CTR or landing page improvements?
- Which pages have traffic but are not indexed in Google?
- Are all sitemaps healthy?

The current product is intentionally lightweight:

- local-first
- API-based
- no backend
- no BigQuery setup required

```
auditmyvisitors report overview
```

```
OVERVIEW  ·  last 28 days
Property: my-website.com

Metric                  Value
Total sessions          12,480
  organic               7,340 (59%)
  direct                3,120 (25%)
Engagement rate         64%

SEARCH CONSOLE
Clicks                  2,105
Impressions             87,400
CTR                     2.4%
Avg. position           14.3

[WARN] Insights

* Search (1)
  - High impressions, but low CTR
    Remedy: 87,400 impressions at only 2.4% CTR. Consider improving title and meta description.
```

## Installation

### macOS and Linux

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/casoon/auditmyvisitors/releases/latest/download/auditmyvisitors-installer.sh | sh
```

Builds exist for macOS on Apple Silicon and Linux on x86_64 and arm64 (static musl). Intel Macs
are not supported; build from source there.

### Windows

On Windows (x64 and arm64), in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/casoon/auditmyvisitors/releases/latest/download/auditmyvisitors-installer.ps1 | iex"
```

Both installers verify the SHA-256 checksum and put `auditmyvisitors` into `~/.local/bin`, adding
that directory to `PATH` if it is missing. Set `AUDITMYVISITORS_UNMANAGED_INSTALL=<dir>` to install
into another directory without touching `PATH`. To pin a release, replace `latest/download` with
`download/vX.Y.Z`.

### Verify the download

Official binaries come only from the
[GitHub releases of `casoon/auditmyvisitors`](https://github.com/casoon/auditmyvisitors/releases) —
built there by the release workflow, never on a developer machine. Each release lists the SHA-256
of every file in `sha256.sum` and carries signed build provenance. To check an archive by hand:

```bash
shasum -a 256 -c auditmyvisitors-aarch64-apple-darwin.tar.gz.sha256
gh attestation verify auditmyvisitors-aarch64-apple-darwin.tar.gz --repo casoon/auditmyvisitors
```

### Build from source

```bash
# Requires Rust (https://rustup.rs) and Google OAuth credentials
git clone https://github.com/casoon/auditmyvisitors
cd auditmyvisitors

# Copy credentials into .env.local (never committed — see .gitignore)
cat > .env.local <<'EOF'
export GOOGLE_CLIENT_ID=...
export GOOGLE_CLIENT_SECRET=...
EOF

# Build (credentials are embedded at compile time)
make release
./target/release/auditmyvisitors --help
```

## Getting started

```bash
# 1. Log in with Google (opens browser)
auditmyvisitors auth login

# 2. Select your GA4 and Search Console property
auditmyvisitors properties select

# 3. Run your first report
auditmyvisitors report overview
```

Running `auditmyvisitors` with no subcommand opens an interactive menu that walks
through setup and every report — the same functionality without flags.

## What it is

`auditmyvisitors` is a local CLI for combined GA4 and Search Console reporting.

It is built for:

- fast site overviews with GA4 + Search Console combined
- page-level analysis (top pages, weakest pages, click-gap, isolated articles)
- GSC site health: sitemap status, URL indexation, crawl coverage
- keyword performance table with top-ranking page per query
- opportunity and risk detection
- exportable PDF reports (up to 200 pages, keyword table, URL inspection)

It is not currently:

- a BI platform
- a Looker Studio replacement
- a BigQuery warehouse product
- a raw-event funnel analysis tool

## Data Scope & Retention

`auditmyvisitors` currently works primarily with the GA4 Data API and aggregated GA4 reporting data, plus Search Console API data. It does not currently depend on BigQuery raw exports.

This matters for planning and interpretation:

- GA4 data retention settings mainly affect non-aggregated data, such as Explorations and funnel-style analyses.
- Standard aggregated GA4 reports are not affected by that retention setting in the same way.
- If you want the longest available retention in a standard GA4 property, increase it in `Admin > Property > Data settings > Data retention`, set `Event data retention` to `14 months`, then click `Save`.
- In many setups, `User data retention` is already set to `14 months`; the setting that often still needs attention is `Event data retention`, which is frequently left at `2 months`.
- You need the `Editor` role to change this setting.
- Important limitation: standard GA4 properties allow `2 months` or `14 months`; `26/38/50 months` are only available in GA4 360, and Large/XL properties can be limited to `2 months`.

In practice, that means `auditmyvisitors` is well suited for:

- live reporting
- comparisons around a specific change date
- page and landing page analysis
- opportunity detection on top of standard GA4 and Search Console data

Current limits to keep in mind:

- no BigQuery dependency in the core product
- no raw-event funnels or event-sequence journey analysis
- no exact query-to-conversion attribution model
- no warehouse-style joins against CRM, CMS, or product databases

If BigQuery support is added later, it should extend the product rather than redefine the core workflow.

## Roadmap

- `Now`: GA4 + Search Console reporting, PDF export, GSC site health (sitemaps, URL inspection), keyword table.
- `Next`: better segmentation, directory analysis, page-type logic, and scoring.
- `Later`: optionally add BigQuery-based raw-data and advanced analysis features for teams that need them.

## Commands

### Authentication

```bash
auditmyvisitors auth login     # Log in via browser
auditmyvisitors auth status    # Check login status
auditmyvisitors auth logout    # Remove stored tokens
```

### Properties

```bash
auditmyvisitors properties list    # List all available properties
auditmyvisitors properties select  # Interactively select active property
```

### Reports

Every report accepts `--days` / `-d` and defaults to the last 28 days.

```bash
# Site overview — traffic, search performance, insights
auditmyvisitors report overview
auditmyvisitors report overview --days 90

# Top pages
auditmyvisitors report top-pages
auditmyvisitors report top-pages --limit 50 --sort-by clicks   # sessions | clicks | impressions

# Single page detail
auditmyvisitors report page --url https://example.com/my-page

# Before/after comparison around a change date
auditmyvisitors report compare --since 2026-03-01 --before 30 --after 30
auditmyvisitors report compare --url https://example.com/page --since 2026-03-01

# Prioritised opportunities (impact x confidence / effort) and an action plan
auditmyvisitors report opportunities

# Query-level search performance, with the best-ranking page per query
auditmyvisitors report queries --limit 100 --sort-by ctr       # clicks | impressions | ctr | position

# Traffic channels with engagement metrics
auditmyvisitors report channels

# Referrals from AI assistants and answer engines
auditmyvisitors report ai-traffic

# Topic clusters across pages and queries
auditmyvisitors report clusters

# Content decay — pages losing search performance period over period
auditmyvisitors report decay

# Audience breakdowns
auditmyvisitors report devices
auditmyvisitors report countries --limit 30
```

### Snapshots

Each overview run stores its key metrics locally, so the next run can compare
against it without fetching history again.

```bash
auditmyvisitors snapshot list
```

### Export

```bash
# PDF (fetches live data, includes site health + keyword table)
auditmyvisitors export pdf
auditmyvisitors export pdf --limit 200 --output ./my-report.pdf
auditmyvisitors export pdf --days 90 --output ./report-90d.pdf

# JSON
auditmyvisitors export json
auditmyvisitors export json --output ./report.json

# CSV (choose a specific report)
auditmyvisitors export csv --report top-pages
auditmyvisitors export csv --report queries --limit 100
```

## Privacy

The tool runs entirely on your local device. There is no server, no backend, no cloud infrastructure.

- OAuth tokens are stored locally in `auditmyvisitors/tokens.json` inside your config directory: `~/.config` on Linux, `~/Library/Application Support` on macOS, `%APPDATA%` on Windows
- No data is shared with third parties
- Read-only access to GA4 and Search Console

Full privacy policy: https://casoon.github.io/auditmyvisitors/docs/guides/data-and-privacy/

## License

MIT
