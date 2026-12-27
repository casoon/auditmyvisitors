//! Growth Drivers Report
//!
//! Identifies what's driving traffic growth or loss by comparing
//! current period vs. previous period across pages, queries, and channels.

use std::collections::HashMap;

use crate::config::AppConfig;
use crate::domain::{
    ChannelGrowthRow, GrowthReport, GrowthRow, Insight, InsightCategory, InsightSeverity, QueryRow,
};
use crate::errors::Result;
use crate::google::{GA4_JOIN_ROWS, SC_MAX_ROWS};
use crate::google::api::GoogleApi;
use crate::google::analytics_data::{DateRange, ReportRequest};
use crate::google::search_console::SearchAnalyticsRequest;
use crate::helpers;

/// Does this row belong to the current period?
///
/// A request with two date ranges comes back with a `date_range_N` tag appended
/// to the dimensions; one with a single range has no tag at all, and every row
/// is current. The tag has to decide it: keying off the metric count instead
/// counted every previous-period row into the current one as well, because
/// these requests ask for exactly one metric and the test was always true.
fn is_current(range_tag: &str) -> bool {
    range_tag == "date_range_0" || !range_tag.starts_with("date_range_")
}

pub async fn build(config: &AppConfig, api: &impl GoogleApi, days: u32) -> Result<GrowthReport> {
    let property_id = config.require_ga4_property()?.to_string();
    let sc_url = config.require_search_console_url()?;
    let property_name = config
        .properties
        .ga4_property_name
        .clone()
        .unwrap_or_else(|| sc_url.to_string());
    let date_label = format!("last {} days vs. previous period", days);

    let (sc_start, sc_end) = helpers::sc_period(days);
    let (sc_prev_start, sc_prev_end) = helpers::sc_prev_period(days);

    // ── Parallel API calls ──────────────────────────────────────────────────
    let (ga_pages, ga_channels, sc_queries_cur, sc_queries_prev) = tokio::join!(
        // GA4: sessions per page (current + previous)
        api.run_report(
            ReportRequest {
                property_id: property_id.clone(),
                date_ranges: vec![DateRange::last_n_days(days), DateRange::prev_period(days)],
                dimensions: vec!["pagePath".into()],
                metrics: vec!["sessions".into()],
                dimension_filter: None,
                limit: Some(GA4_JOIN_ROWS),
                order_by: Some(vec![serde_json::json!({
                    "metric": { "metricName": "sessions" },
                    "desc": true
                })]),
            },
        ),
        // GA4: sessions per channel (current + previous)
        api.run_report(
            ReportRequest {
                property_id: property_id.clone(),
                date_ranges: vec![DateRange::last_n_days(days), DateRange::prev_period(days)],
                dimensions: vec!["sessionDefaultChannelGroup".into()],
                metrics: vec!["sessions".into()],
                dimension_filter: None,
                limit: Some(200),
                order_by: None,
            },
        ),
        // SC: queries current period
        api.search_analytics(
            SearchAnalyticsRequest {
                site_url: sc_url.to_string(),
                start_date: sc_start,
                end_date: sc_end,
                dimensions: vec!["query".into()],
                page_filter: None,
                row_limit: Some(SC_MAX_ROWS),
            },
        ),
        // SC: queries previous period
        api.search_analytics(
            SearchAnalyticsRequest {
                site_url: sc_url.to_string(),
                start_date: sc_prev_start,
                end_date: sc_prev_end,
                dimensions: vec!["query".into()],
                page_filter: None,
                row_limit: Some(SC_MAX_ROWS),
            },
        ),
    );

    let ga_pages = ga_pages?;
    let ga_channels = ga_channels?;
    let sc_cur = sc_queries_cur?;
    let sc_prev = sc_queries_prev?;

    // ── Page growth (GA4) ───────────────────────────────────────────────────
    let mut page_current: HashMap<String, f64> = HashMap::new();
    let mut page_previous: HashMap<String, f64> = HashMap::new();

    for row in &ga_pages.rows {
        let path = row.dimension_values.first().cloned().unwrap_or_default();
        let range_idx = row.dimension_values.last().cloned().unwrap_or_default();
        let sessions: f64 = row.metric_values.first().and_then(|v| v.parse().ok()).unwrap_or(0.0);

        if is_current(&range_idx) {
            *page_current.entry(path.clone()).or_default() += sessions;
        }
        if range_idx == "date_range_1" {
            *page_previous.entry(path).or_default() += sessions;
        }
    }

    // Pages without any session left are missing from the current period, not zero in it.
    for path in page_previous.keys() {
        page_current.entry(path.clone()).or_default();
    }

    let mut page_growth: Vec<GrowthRow> = page_current
        .iter()
        .map(|(path, &cur)| {
            let prev = page_previous.get(path).copied().unwrap_or(0.0);
            GrowthRow {
                label: path.clone(),
                current: cur,
                previous: prev,
                delta: cur - prev,
                delta_pct: helpers::pct_change(prev, cur),
            }
        })
        .collect();

    page_growth.sort_by(|a, b| b.delta.partial_cmp(&a.delta).unwrap_or(std::cmp::Ordering::Equal));
    let top_growing_pages: Vec<GrowthRow> = page_growth.iter().filter(|r| r.delta > 0.0).take(10).cloned().collect();

    page_growth.sort_by(|a, b| a.delta.partial_cmp(&b.delta).unwrap_or(std::cmp::Ordering::Equal));
    let top_declining_pages: Vec<GrowthRow> = page_growth.iter().filter(|r| r.delta < 0.0).take(10).cloned().collect();

    // ── Channel growth (GA4) ────────────────────────────────────────────────
    let mut ch_current: HashMap<String, i64> = HashMap::new();
    let mut ch_previous: HashMap<String, i64> = HashMap::new();

    for row in &ga_channels.rows {
        let channel = row.dimension_values.first().cloned().unwrap_or_default();
        let range_idx = row.dimension_values.last().cloned().unwrap_or_default();
        let sessions: i64 = row.metric_values.first().and_then(|v| v.parse().ok()).unwrap_or(0);

        if is_current(&range_idx) {
            *ch_current.entry(channel.clone()).or_default() += sessions;
        }
        if range_idx == "date_range_1" {
            *ch_previous.entry(channel).or_default() += sessions;
        }
    }

    // As with the pages: a channel without sessions left is missing, not zero.
    for channel in ch_previous.keys() {
        ch_current.entry(channel.clone()).or_default();
    }

    let mut channel_growth: Vec<ChannelGrowthRow> = ch_current
        .iter()
        .map(|(ch, &cur)| {
            let prev = ch_previous.get(ch).copied().unwrap_or(0);
            ChannelGrowthRow {
                channel: ch.clone(),
                current_sessions: cur,
                previous_sessions: prev,
                delta: cur - prev,
                delta_pct: helpers::pct_change(prev as f64, cur as f64),
            }
        })
        .collect();
    channel_growth.sort_by_key(|c| std::cmp::Reverse(c.delta));

    // ── Query growth (SC) ───────────────────────────────────────────────────
    let mut q_cur_map: HashMap<String, f64> = HashMap::new();
    let mut q_prev_map: HashMap<String, f64> = HashMap::new();

    for row in &sc_cur.rows {
        let q = row.keys.first().cloned().unwrap_or_default();
        q_cur_map.insert(q, row.clicks);
    }
    for row in &sc_prev.rows {
        let q = row.keys.first().cloned().unwrap_or_default();
        q_prev_map.insert(q, row.clicks);
    }

    let mut query_growth: Vec<GrowthRow> = q_cur_map
        .iter()
        .map(|(q, &cur)| {
            let prev = q_prev_map.get(q).copied().unwrap_or(0.0);
            GrowthRow {
                label: q.clone(),
                current: cur,
                previous: prev,
                delta: cur - prev,
                delta_pct: helpers::pct_change(prev, cur),
            }
        })
        .collect();
    query_growth.sort_by(|a, b| b.delta.partial_cmp(&a.delta).unwrap_or(std::cmp::Ordering::Equal));
    let top_growing_queries: Vec<GrowthRow> = query_growth.iter().filter(|r| r.delta > 0.0).take(10).cloned().collect();

    // New queries: in current period but not in previous
    let new_queries: Vec<QueryRow> = sc_cur
        .rows
        .iter()
        .filter(|r| {
            let q = r.keys.first().cloned().unwrap_or_default();
            !q_prev_map.contains_key(&q) && r.clicks >= 1.0
        })
        .take(20)
        .map(|r| QueryRow {
            query: r.keys.first().cloned().unwrap_or_default(),
            clicks: r.clicks,
            impressions: r.impressions,
            ctr: r.ctr,
            position: r.position,
            intent: None,
            top_page: None,
        })
        .collect();

    // ── Insights ────────────────────────────────────────────────────────────
    let mut insights = Vec::new();

    if let Some(top) = top_growing_pages.first() {
        insights.push(Insight {
            severity: InsightSeverity::Positive,
            category: InsightCategory::Traffic,
            headline: format!("Strongest growth driver: {}", top.label),
            explanation: format!(
                "+{:.0} sessions compared to previous period ({:+.0}%)",
                top.delta, top.delta_pct
            ),
        });
    }

    if !top_declining_pages.is_empty() {
        let total_loss: f64 = top_declining_pages.iter().map(|r| r.delta).sum();
        insights.push(Insight {
            severity: InsightSeverity::Warning,
            category: InsightCategory::Traffic,
            headline: format!("{} pages with decline", top_declining_pages.len()),
            explanation: format!("{:.0} fewer sessions compared to previous period", total_loss.abs()),
        });
    }

    if !new_queries.is_empty() {
        let new_clicks: f64 = new_queries.iter().map(|q| q.clicks).sum();
        insights.push(Insight {
            severity: InsightSeverity::Info,
            category: InsightCategory::Search,
            headline: format!("{} new search queries discovered", new_queries.len()),
            explanation: format!("{:.0} clicks from queries not present in the previous period", new_clicks),
        });
    }

    // Channel shift insight
    if let Some(fastest) = channel_growth.iter().filter(|c| c.delta > 0).max_by_key(|c| c.delta) {
        insights.push(Insight {
            severity: InsightSeverity::Info,
            category: InsightCategory::Traffic,
            headline: format!("Strongest channel growth: {}", fastest.channel),
            explanation: format!("+{} Sessions ({:+.0}%)", fastest.delta, fastest.delta_pct),
        });
    }

    Ok(GrowthReport {
        property_name,
        date_range: date_label,
        top_growing_pages,
        top_declining_pages,
        top_growing_queries,
        new_queries,
        channel_growth,
        insights,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::google::api::FixtureGoogleApi;

    fn config() -> AppConfig {
        let mut c = AppConfig::default();
        c.set_ga4_property("properties/1".into(), "example.com".into());
        c.set_search_console_url("https://example.com/".into());
        c
    }

    fn api(pages: Vec<(Vec<&str>, Vec<&str>)>, channels: Vec<(Vec<&str>, Vec<&str>)>) -> FixtureGoogleApi {
        FixtureGoogleApi::new()
            .with_report(&["pagePath"], pages)
            .with_report(&["sessionDefaultChannelGroup"], channels)
            .with_search_at(&["query"], &helpers::sc_period(28).0, vec![])
            .with_search_at(&["query"], &helpers::sc_prev_period(28).0, vec![])
    }

    /// The whole report is current-versus-previous, so a row tagged
    /// `date_range_1` must land in the previous bucket and nowhere else.
    #[tokio::test]
    async fn the_previous_period_does_not_leak_into_the_current_one() {
        let report = build(
            &config(),
            &api(
                vec![
                    (vec!["/a", "date_range_0"], vec!["100"]),
                    (vec!["/a", "date_range_1"], vec!["80"]),
                ],
                vec![],
            ),
            28,
        )
        .await
        .unwrap();

        let row = report
            .top_growing_pages
            .iter()
            .find(|r| r.label == "/a")
            .expect("a page that grew from 80 to 100");
        assert_eq!(row.current, 100.0, "current period only");
        assert_eq!(row.previous, 80.0);
        assert_eq!(row.delta, 20.0);
    }

    /// Same split for channels.
    #[tokio::test]
    async fn channel_growth_separates_the_periods() {
        let report = build(
            &config(),
            &api(
                vec![],
                vec![
                    (vec!["Organic Search", "date_range_0"], vec!["500"]),
                    (vec!["Organic Search", "date_range_1"], vec!["400"]),
                    (vec!["Direct", "date_range_0"], vec!["100"]),
                    (vec!["Direct", "date_range_1"], vec!["300"]),
                ],
            ),
            28,
        )
        .await
        .unwrap();

        let organic = report
            .channel_growth
            .iter()
            .find(|c| c.channel == "Organic Search")
            .unwrap();
        assert_eq!(organic.current_sessions, 500);
        assert_eq!(organic.previous_sessions, 400);
        assert_eq!(organic.delta, 100);

        let direct = report
            .channel_growth
            .iter()
            .find(|c| c.channel == "Direct")
            .unwrap();
        assert_eq!(direct.delta, -200);
        // sorted by delta, biggest gain first
        assert_eq!(report.channel_growth[0].channel, "Organic Search");
    }

    /// A page that only exists in the current period grew from nothing, and one
    /// that only exists in the previous period is not a grower at all.
    #[tokio::test]
    async fn pages_present_in_only_one_period() {
        let report = build(
            &config(),
            &api(
                vec![
                    (vec!["/new", "date_range_0"], vec!["50"]),
                    (vec!["/gone", "date_range_1"], vec!["70"]),
                ],
                vec![],
            ),
            28,
        )
        .await
        .unwrap();

        let new = report
            .top_growing_pages
            .iter()
            .find(|r| r.label == "/new")
            .expect("the new page counts as growth");
        assert_eq!(new.previous, 0.0);
        assert_eq!(new.delta, 50.0);

        assert!(
            !report.top_growing_pages.iter().any(|r| r.label == "/gone"),
            "a page with no current sessions cannot be growing"
        );
    }

    /// GA4 returns no row for a page without sessions. Losing all of them is the
    /// biggest decline there is, not a missing one.
    #[tokio::test]
    async fn a_vanished_page_is_a_decliner() {
        let report = build(
            &config(),
            &api(vec![(vec!["/gone", "date_range_1"], vec!["900"])], vec![]),
            28,
        )
        .await
        .unwrap();

        assert_eq!(report.top_declining_pages.len(), 1);
        assert_eq!(report.top_declining_pages[0].label, "/gone");
        assert_eq!(report.top_declining_pages[0].delta, -900.0);
        assert_eq!(report.top_declining_pages[0].delta_pct, -100.0);
    }

    #[tokio::test]
    async fn a_vanished_channel_stays_in_the_list() {
        let report = build(
            &config(),
            &api(vec![], vec![(vec!["Paid Search", "date_range_1"], vec!["300"])]),
            28,
        )
        .await
        .unwrap();

        assert_eq!(report.channel_growth.len(), 1);
        assert_eq!(report.channel_growth[0].delta, -300);
    }
}
