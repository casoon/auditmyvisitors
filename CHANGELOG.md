# Changelog

All notable changes to auditmyvisitors are listed here. auditmyvisitors follows
[Semantic Versioning](https://semver.org/): while in 0.x, a minor version may contain breaking changes.

## [Unreleased]

## [0.3.2] - 2026-12-27

### Added

- **Releases:** every release ships a `SHA256SUMS` file and a signed build provenance attestation, and the installer verifies the download against it. Details: [Installation](https://github.com/casoon/auditmyvisitors#installation).

### Changed

- **Compare:** if the days after the change are not complete yet, both windows are shortened and the summary says so; the missing days no longer show up as a drop.
- **Pages:** the project site uses the current shared theme (0.30.4).
- **Pages:** the footer links the matching CASOON service page.
- **Pages:** the project site replaces the former product website; the README links its privacy page.
- **Pages:** the start page shows a "Works with" band for GA4 and Search Console, a release teaser,
  an FAQ and a closing link to the quickstart, and the footer follows the page language (theme 0.12.3).
- **Reports:** Search Console figures now end three days ago instead of yesterday, because Google publishes final data late. The missing days made every search trend look worse than it was, most of all with a short `--days`. Details: [Reports](https://casoon.github.io/auditmyvisitors/docs/guides/reports/).

### Fixed

- **Clusters:** the same data gives the same topic clusters on every run.
- **Compare:** a page without search data after the change is no longer reported as an improved ranking.
- **Export:** the `PARTIAL DATA` notice goes to stderr, so JSON and CSV written to stdout stay valid.
- **Growth:** pages that lost all their sessions appear among the declining pages.
- **Opportunities:** intent mismatches use the real engagement rate; it was always taken as 0 %.
- **Queries:** intent signal words such as `abo` or `top` no longer match inside other words ("about", "laptop").
- **Reports:** long queries and URLs with umlauts or other non-ASCII characters no longer crash the output.
- **Top pages:** engagement rate, bounce rate and session duration are averaged over all channels by sessions; before, a single channel decided them.
- **Top pages:** clicks and impressions of several URLs with the same path add up instead of replacing each other.
- **Trends:** the weekly trend compares the last two complete weeks; the running week is marked as partial.

