//! Shared helper functions used across reports, insights, and exports.

use std::collections::HashMap;
use crate::domain::{PageSummary, QueryRow, SearchPerformanceBreakdown};

// ─── Date helpers ────────────────────────────────────────────────────────────

/// Search Console publishes final data two to three days late, so the most
/// recent days are missing or incomplete. Every window ends this many days ago.
pub const SC_LAG_DAYS: u32 = 3;

pub fn days_ago(days: u32) -> String {
    let date = chrono::Utc::now() - chrono::Duration::days(days as i64);
    date.format("%Y-%m-%d").to_string()
}

/// Start and end of the last `days` days Search Console has final data for.
pub fn sc_period(days: u32) -> (String, String) {
    (days_ago(SC_LAG_DAYS + days - 1), days_ago(SC_LAG_DAYS))
}

/// Start and end of the period of the same length before [`sc_period`].
pub fn sc_prev_period(days: u32) -> (String, String) {
    (days_ago(SC_LAG_DAYS + days * 2 - 1), days_ago(SC_LAG_DAYS + days))
}

// ─── Text helpers ────────────────────────────────────────────────────────────

/// Shorten `s` to at most `max` characters, `suffix` included.
/// Counts characters, not bytes: slicing bytes panics inside an umlaut.
pub fn shorten(s: &str, max: usize, suffix: &str) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let keep = max - suffix.chars().count();
    s.chars().take(keep).chain(suffix.chars()).collect()
}

// ─── Metric helpers ──────────────────────────────────────────────────────────

/// Percentage change between two values. Returns 0.0 if `prev` is zero.
pub fn pct_change(prev: f64, curr: f64) -> f64 {
    if prev == 0.0 { return 0.0; }
    (curr - prev) / prev * 100.0
}

// ─── URL helpers ─────────────────────────────────────────────────────────────

/// Extract the path component from a URL string.
/// Falls back to the input if parsing fails.
pub fn extract_path(url: &str) -> String {
    url::Url::parse(url)
        .map(|u| u.path().to_string())
        .unwrap_or_else(|_| url.to_string())
}

/// Match a full Search Console URL to a GA4 page path in the given map.
/// Tries direct key match first, then falls back to path-only match.
pub fn match_sc_url_to_path<V>(page_url: &str, page_map: &HashMap<String, V>) -> Option<String> {
    if page_map.contains_key(page_url) {
        return Some(page_url.to_string());
    }
    if let Ok(parsed) = url::Url::parse(page_url) {
        let path = parsed.path().to_string();
        if page_map.contains_key(&path) {
            return Some(path);
        }
        // Try with trailing slash stripped
        let trimmed = path.trim_end_matches('/');
        if trimmed != path && page_map.contains_key(trimmed) {
            return Some(trimmed.to_string());
        }
        // Try with trailing slash added
        let with_slash = format!("{}/", trimmed);
        if page_map.contains_key(&with_slash) {
            return Some(with_slash);
        }
    }
    None
}

/// Add one Search Console row to running totals. The position is an average, so
/// it is weighted by impressions.
fn add_search_row(
    (clicks, impressions, ctr, position): (&mut f64, &mut f64, &mut f64, &mut f64),
    row: &crate::google::search_console::SearchAnalyticsRow,
) {
    let total = *impressions + row.impressions;
    if total > 0.0 {
        *position = (*position * *impressions + row.position * row.impressions) / total;
    }
    *clicks += row.clicks;
    *impressions = total;
    *ctr = if total > 0.0 { *clicks / total } else { 0.0 };
}

/// Sum of several Search Console rows, with the position weighted by impressions.
pub fn sum_search_rows(
    rows: &[crate::google::search_console::SearchAnalyticsRow],
) -> SearchPerformanceBreakdown {
    let mut s = SearchPerformanceBreakdown::default();
    for row in rows {
        add_search_row(
            (&mut s.clicks, &mut s.impressions, &mut s.ctr, &mut s.average_position),
            row,
        );
    }
    s
}

/// Merge Search Console page-level data into a GA4 page map.
///
/// Several URLs can belong to one path (`/a`, `/a/`, `/a#faq`); their figures add up.
pub fn merge_sc_into_page_map(
    sc_rows: &[crate::google::search_console::SearchAnalyticsRow],
    page_map: &mut HashMap<String, PageSummary>,
) {
    for row in sc_rows {
        let page_url = row.keys.first().cloned().unwrap_or_default();
        if let Some(key) = match_sc_url_to_path(&page_url, page_map) {
            if let Some(entry) = page_map.get_mut(&key) {
                let s = &mut entry.search;
                add_search_row(
                    (&mut s.clicks, &mut s.impressions, &mut s.ctr, &mut s.average_position),
                    row,
                );
            }
        }
    }
}

pub fn merge_sc_queries_into_page_map(
    sc_rows: &[crate::google::search_console::SearchAnalyticsRow],
    page_map: &mut HashMap<String, PageSummary>,
) {
    let mut per_page: HashMap<String, HashMap<String, QueryRow>> = HashMap::new();

    for row in sc_rows {
        let page_url = row.keys.first().cloned().unwrap_or_default();
        let query = row.keys.get(1).cloned().unwrap_or_default();
        if query.is_empty() {
            continue;
        }

        if let Some(key) = match_sc_url_to_path(&page_url, page_map) {
            let q = per_page.entry(key).or_default().entry(query.clone()).or_insert_with(|| QueryRow {
                query,
                clicks: 0.0,
                impressions: 0.0,
                ctr: 0.0,
                position: 0.0,
                intent: None,
                top_page: None,
            });
            add_search_row((&mut q.clicks, &mut q.impressions, &mut q.ctr, &mut q.position), row);
        }
    }

    for (key, queries) in per_page {
        if let Some(entry) = page_map.get_mut(&key) {
            let mut top: Vec<QueryRow> = queries.into_values().collect();
            top.sort_by(|a, b| b.clicks.total_cmp(&a.clicks).then_with(|| a.query.cmp(&b.query)));
            top.truncate(5);
            entry.search.top_queries = top;
        }
    }
}

// ─── Brand classification ───────────────────────────────────────────────────

/// Classify a query as brand or non-brand.
/// A query is "brand" if any brand term appears as a substring (case-insensitive).
pub fn is_brand_query(query: &str, brand_terms: &[String]) -> bool {
    if brand_terms.is_empty() {
        return false;
    }
    let q = query.to_lowercase();
    brand_terms.iter().any(|term| q.contains(&term.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Byte slicing panicked whenever the cut fell inside a multi-byte character.
    #[test]
    fn shorten_cuts_between_characters() {
        let q = format!("{}ü für wärmepumpen", "a".repeat(38));
        assert_eq!(shorten(&q, 40, "…"), format!("{}ü…", "a".repeat(38)));
        assert_eq!(shorten(&"ü".repeat(60), 45, "..."), format!("{}...", "ü".repeat(42)));
    }

    #[test]
    fn shorten_keeps_text_that_fits() {
        assert_eq!(shorten("wärme", 5, "…"), "wärme", "five characters, six bytes");
    }

    /// Both windows are full length, adjacent, and end before the lag.
    #[test]
    fn search_console_periods_leave_out_the_lag() {
        assert_eq!(sc_period(7), (days_ago(9), days_ago(3)));
        assert_eq!(sc_prev_period(7), (days_ago(16), days_ago(10)));
    }

    #[test]
    fn pct_change_positive() {
        assert!((pct_change(100.0, 120.0) - 20.0).abs() < 0.001);
    }

    #[test]
    fn pct_change_negative() {
        assert!((pct_change(100.0, 80.0) - (-20.0)).abs() < 0.001);
    }

    #[test]
    fn pct_change_zero_base() {
        assert_eq!(pct_change(0.0, 50.0), 0.0);
    }

    #[test]
    fn pct_change_no_change() {
        assert!((pct_change(100.0, 100.0)).abs() < 0.001);
    }

    #[test]
    fn extract_path_from_full_url() {
        assert_eq!(extract_path("https://example.com/blog/post"), "/blog/post");
    }

    #[test]
    fn extract_path_from_path() {
        assert_eq!(extract_path("/blog/post"), "/blog/post");
    }

    #[test]
    fn url_matching_direct() {
        let mut map = HashMap::new();
        map.insert("https://example.com/page".into(), 1);
        assert_eq!(
            match_sc_url_to_path("https://example.com/page", &map),
            Some("https://example.com/page".into())
        );
    }

    #[test]
    fn url_matching_path_fallback() {
        let mut map = HashMap::new();
        map.insert("/page".into(), 1);
        assert_eq!(
            match_sc_url_to_path("https://example.com/page", &map),
            Some("/page".into())
        );
    }

    #[test]
    fn url_matching_trailing_slash() {
        let mut map = HashMap::new();
        map.insert("/page".into(), 1);
        assert_eq!(
            match_sc_url_to_path("https://example.com/page/", &map),
            Some("/page".into())
        );
    }

    #[test]
    fn brand_query_match() {
        let terms = vec!["mycompany".into(), "my brand".into()];
        assert!(is_brand_query("mycompany login", &terms));
        assert!(is_brand_query("how to use MyCompany", &terms));
        assert!(is_brand_query("my brand reviews", &terms));
        assert!(!is_brand_query("generic search term", &terms));
    }

    #[test]
    fn brand_query_empty_terms() {
        assert!(!is_brand_query("anything", &[]));
    }

    #[test]
    fn url_matching_no_match() {
        let mut map = HashMap::new();
        map.insert("/other".into(), 1);
        assert_eq!(
            match_sc_url_to_path("https://example.com/page", &map),
            None
        );
    }
}
