use anyhow::Context;
use crate::ui::spinner;
use crate::ui::style::Paint;

use crate::config::AppConfig;
use crate::errors::without_search_console;
use crate::google::{self, api::GoogleApi};
use crate::{auth, export, narrative, reports, snapshots, ui};

// ─── Time range ─────────────────────────────────────────────────────────────

fn ask_days() -> anyhow::Result<u32> {
    let options = vec![
        "Last 7 days",
        "Last 28 days (default)",
        "Last 90 days",
        "Custom range…",
    ];

    let choice = inquire::Select::new("Select time range:", options)
        .with_starting_cursor(1)
        .prompt()?;

    match choice {
        "Last 7 days" => Ok(7),
        "Last 90 days" => Ok(90),
        "Custom range…" => {
            let days: u32 = inquire::CustomType::new("Number of days:")
                .with_default(28)
                .prompt()?;
            Ok(days)
        }
        _ => Ok(28),
    }
}

// ─── Main menu ──────────────────────────────────────────────────────────────

const MENU_PAGE_DETAIL: &str = "Drill into a page…";
const MENU_EXPORT: &str = "Export…";
const MENU_PROPERTY: &str = "Switch property";
const MENU_EXIT: &str = "Exit";

pub async fn report_loop(config: &mut AppConfig) -> anyhow::Result<()> {
    let days = ask_days()?;
    println!();

    // Run the full report immediately on first entry
    let mut api = google::api::HttpGoogleApi::new(
        auth::ensure_valid_token()
            .await
            .context("Failed to refresh token")?,
    );
    run_full_report(config, &api, days).await.unwrap_or_else(|e| {
        eprintln!("\n{} {}\n", "Error:".err(), e);
    });

    loop {
        let menu = vec![
            MENU_PAGE_DETAIL,
            MENU_EXPORT,
            MENU_PROPERTY,
            MENU_EXIT,
        ];

        let choice = inquire::Select::new("What would you like to do next?", menu).prompt()?;

        // Refresh token before each action
        if choice != MENU_EXIT {
            api = google::api::HttpGoogleApi::new(
                auth::ensure_valid_token()
                    .await
                    .context("Failed to refresh token")?,
            );
        }

        match choice {
            MENU_PAGE_DETAIL => run_page_detail(config, &api, days).await,
            MENU_EXPORT => run_export(config, &api, days).await,
            MENU_PROPERTY => {
                super::setup::ensure_ready(config).await?;
                api = google::api::HttpGoogleApi::new(auth::ensure_valid_token().await?);
                Ok(())
            }
            MENU_EXIT => {
                println!("Goodbye!");
                break;
            }
            _ => Ok(()),
        }
        .unwrap_or_else(|e| {
            eprintln!("\n{} {}\n", "Error:".err(), e);
        });
    }

    Ok(())
}

// ─── Full Report ────────────────────────────────────────────────────────────

async fn run_full_report(config: &AppConfig, api: &impl GoogleApi, days: u32) -> anyhow::Result<()> {
    // 1. Overview
    let pb = spinner("Loading overview…");
    let overview = reports::overview::build(config, api, days).await?;
    pb.finish_and_clear();
    ui::print_overview(&overview);

    // Snapshot comparison
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    if let Ok(Some(prev)) = snapshots::load_previous(&overview.property_name, &today) {
        ui::print_snapshot_comparison(&prev, &overview);
    }

    // Auto-save snapshot
    let snap = snapshots::Snapshot {
        date: today,
        days,
        sessions: overview.traffic.total_sessions,
        organic_sessions: overview.traffic.organic_sessions,
        engagement_rate: overview.engagement_rate,
        clicks: overview.search.clicks,
        impressions: overview.search.impressions,
        ctr: overview.search.ctr,
        avg_position: overview.search.average_position,
    };
    let _ = snapshots::save(&overview.property_name, &snap);

    // 2. Growth Drivers
    let pb = spinner("Analyzing growth drivers…");
    let growth = without_search_console(reports::growth::build(config, api, days).await)?;
    pb.finish_and_clear();
    if let Some(growth) = &growth {
        ui::print_growth(growth);
    }

    // 3. Weekly Trends
    let pb = spinner("Loading weekly trends…");
    let trends = without_search_console(reports::trends::build(config, api, days).await)?;
    pb.finish_and_clear();
    if let Some(trends) = &trends {
        ui::print_trends(trends);
    }

    // 4. Top Pages
    let pb = spinner("Loading top pages…");
    let top_pages = reports::top_pages::build(config, api, days, 500, "sessions").await?;
    pb.finish_and_clear();
    ui::print_top_pages(&top_pages);

    // 5. Channels
    let pb = spinner("Loading channel analysis…");
    let channels = reports::channels::build(config, api, days).await?;
    pb.finish_and_clear();
    ui::print_channels(&channels);

    // 6. Queries
    let pb = spinner("Analyzing search queries…");
    let queries = without_search_console(reports::queries::build(config, api, days, 30, "clicks").await)?;
    pb.finish_and_clear();
    if let Some(queries) = &queries {
        ui::print_queries(queries);
    }

    // 7. Opportunities
    let pb = spinner("Analyzing opportunities…");
    let opportunities = without_search_console(reports::opportunities::build(config, api, days).await)?;
    pb.finish_and_clear();
    if let Some(opportunities) = &opportunities {
        ui::print_opportunities(opportunities);
    }

    // 8. Topic Clusters
    let pb = spinner("Analyzing topic clusters…");
    let clusters = without_search_console(reports::clusters::build(config, api, days).await)?;
    pb.finish_and_clear();
    if let Some(clusters) = &clusters {
        ui::print_clusters(clusters);
    }

    // 9. AI Traffic
    let pb = spinner("Analyzing AI traffic…");
    let ai = reports::ai_traffic::build(config, api, days).await?;
    pb.finish_and_clear();
    ui::print_ai_traffic(&ai);

    // 10. Devices
    let pb = spinner("Loading device analysis…");
    let devices = reports::devices::build(config, api, days).await?;
    pb.finish_and_clear();
    ui::print_devices(&devices);

    // 11. Countries
    let pb = spinner("Loading country analysis…");
    let countries = reports::countries::build(config, api, days, 20).await?;
    pb.finish_and_clear();
    ui::print_countries(&countries);

    // 12. Content Decay
    let pb = spinner("Analyzing content decay…");
    let decay = without_search_console(reports::decay::build(config, api, days).await)?;
    pb.finish_and_clear();
    if let Some(decay) = &decay {
        ui::print_decay(decay);
    }

    // Management Summary (Narrative Engine)
    let narrative_input = narrative::NarrativeInput {
        overview: Some(&overview),
        top_pages: Some(&top_pages),
        opportunities: opportunities.as_ref(),
        growth: growth.as_ref(),
        ai_traffic: Some(&ai),
        clusters: clusters.as_ref(),
    };
    let summary = narrative::management_summary(&narrative_input);
    ui::print_management_summary(&summary);
    if config.properties.search_console_url.is_none() {
        ui::print_search_console_hint();
    }

    ui::print_truncation_warnings(&api.truncations());

    println!(
        "{}\n",
        "── Report complete ──".muted()
    );

    // Offer export
    let export_opts = vec![
        "Save as PDF (recommended)",
        "Save as JSON",
        "Continue without saving",
    ];
    let export_choice = inquire::Select::new("What should be saved from this report?", export_opts)
        .with_starting_cursor(0)
        .prompt()?;

    match export_choice {
        "Save as PDF (recommended)" => {
            export_pdf(config, &overview, &top_pages).await?;
        }
        "Save as JSON" => {
            export_json(&overview, &top_pages)?;
        }
        _ => {}
    }

    Ok(())
}

async fn run_page_detail(config: &AppConfig, api: &impl GoogleApi, days: u32) -> anyhow::Result<()> {
    let url: String = inquire::Text::new("Which page should be analyzed?")
        .with_placeholder("/blog/my-article")
        .prompt()?;

    let pb = spinner(&format!("Loading details for {}…", url));
    let report = reports::page_detail::build(config, api, &url, days).await?;
    pb.finish_and_clear();
    ui::print_page_detail(&report);

    Ok(())
}

// ─── Export ─────────────────────────────────────────────────────────────────

const EXP_PDF: &str = "PDF (full report)";
const EXP_JSON: &str = "JSON (overview + top pages)";
const EXP_CSV: &str = "CSV (choose report)";
const EXP_BACK: &str = "<- Back";

async fn run_export(config: &AppConfig, api: &impl GoogleApi, days: u32) -> anyhow::Result<()> {
    let options = vec![EXP_PDF, EXP_JSON, EXP_CSV, EXP_BACK];
    let choice = inquire::Select::new("Export format:", options).prompt()?;

    match choice {
        EXP_PDF => {
            let pb = spinner("Loading data…");
            let (overview, top_pages) = tokio::join!(
                reports::overview::build(config, api, days),
                reports::top_pages::build(config, api, days, 500, "sessions"),
            );
            let overview = overview?;
            let top_pages = top_pages?;
            pb.finish_and_clear();

            export_pdf(config, &overview, &top_pages).await?;
        }
        EXP_JSON => {
            let pb = spinner("Loading data…");
            let (overview, top_pages) = tokio::join!(
                reports::overview::build(config, api, days),
                reports::top_pages::build(config, api, days, 50, "sessions"),
            );
            let overview = overview?;
            let top_pages = top_pages?;
            pb.finish_and_clear();

            export_json(&overview, &top_pages)?;
        }
        EXP_CSV => {
            let csv_options = vec![
                "Top Pages",
                "Search Queries",
                "Opportunities",
                "Topic Clusters",
                "Channels",
                "Devices",
                "Countries",
                "Content Decay",
            ];
            let csv_choice = inquire::Select::new("Which report as CSV?", csv_options).prompt()?;

            let default_name = format!(
                "{}-{}.csv",
                csv_choice.to_lowercase().replace(' ', "-"),
                chrono::Utc::now().format("%Y-%m-%d")
            );
            let path: String = inquire::Text::new("Save path:")
                .with_default(&default_name)
                .prompt()?;

            let pb = spinner("Loading data…");

            let csv_bytes: Vec<u8> = match csv_choice {
                "Top Pages" => {
                    let r = reports::top_pages::build(config, api, days, 50, "sessions").await?;
                    pb.finish_and_clear();
                    let mut buf = Vec::new();
                    export::csv::write_top_pages(&r, &mut buf)?;
                    buf
                }
                "Search Queries" => {
                    let r = reports::queries::build(config, api, days, 100, "clicks").await?;
                    pb.finish_and_clear();
                    let mut buf = Vec::new();
                    export::csv::write_queries(&r, &mut buf)?;
                    buf
                }
                "Opportunities" => {
                    let r = reports::opportunities::build(config, api, days).await?;
                    pb.finish_and_clear();
                    let mut buf = Vec::new();
                    export::csv::write_opportunities(&r, &mut buf)?;
                    buf
                }
                "Topic Clusters" => {
                    let r = reports::clusters::build(config, api, days).await?;
                    pb.finish_and_clear();
                    let mut buf = Vec::new();
                    export::csv::write_clusters(&r, &mut buf)?;
                    buf
                }
                "Channels" => {
                    let r = reports::channels::build(config, api, days).await?;
                    pb.finish_and_clear();
                    let mut buf = Vec::new();
                    export::csv::write_channels(&r, &mut buf)?;
                    buf
                }
                "Devices" => {
                    let r = reports::devices::build(config, api, days).await?;
                    pb.finish_and_clear();
                    let mut buf = Vec::new();
                    export::csv::write_devices(&r, &mut buf)?;
                    buf
                }
                "Countries" => {
                    let r = reports::countries::build(config, api, days, 50).await?;
                    pb.finish_and_clear();
                    let mut buf = Vec::new();
                    export::csv::write_countries(&r, &mut buf)?;
                    buf
                }
                "Content Decay" => {
                    let r = reports::decay::build(config, api, days).await?;
                    pb.finish_and_clear();
                    let mut buf = Vec::new();
                    export::csv::write_decay(&r, &mut buf)?;
                    buf
                }
                _ => {
                    pb.finish_and_clear();
                    return Ok(());
                }
            };

            if let Some(parent) = std::path::Path::new(&path).parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, &csv_bytes)?;
            println!("{} CSV saved: {}", "✓".ok(), path.accent());
        }
        _ => {} // EXP_BACK
    }

    Ok(())
}

// ─── Export helpers ─────────────────────────────────────────────────────────

async fn export_pdf(
    config: &AppConfig,
    overview: &crate::domain::SiteOverviewReport,
    top_pages: &crate::domain::TopPagesReport,
) -> anyhow::Result<()> {
    let property_slug = config
        .properties
        .ga4_property_name
        .as_deref()
        .unwrap_or("report")
        .to_lowercase()
        .replace(' ', "-");

    let default_path = format!(
        "output/{}-{}.pdf",
        property_slug,
        chrono::Utc::now().format("%Y-%m-%d")
    );

    let path: String = inquire::Text::new("Save path:")
        .with_default(&default_path)
        .prompt()?;

    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Cannot create directory {}", parent.display()))?;
    }

    let vm = export::builder::build_view_model(overview, top_pages, None, None, 20);
    export::pdf::generate(&vm, &path).context("PDF export failed")?;

    println!("{} PDF saved: {}", "✓".ok(), path.accent());
    Ok(())
}

fn export_json(
    overview: &crate::domain::SiteOverviewReport,
    top_pages: &crate::domain::TopPagesReport,
) -> anyhow::Result<()> {
    #[derive(serde::Serialize)]
    struct JsonExport<'a> {
        overview: &'a crate::domain::SiteOverviewReport,
        top_pages: &'a crate::domain::TopPagesReport,
    }

    let default_path = format!(
        "output/report-{}.json",
        chrono::Utc::now().format("%Y-%m-%d")
    );

    let path: String = inquire::Text::new("Save path:")
        .with_default(&default_path)
        .prompt()?;

    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(&JsonExport { overview, top_pages })?;
    std::fs::write(&path, &json)?;

    println!("{} JSON saved: {}", "✓".ok(), path.accent());
    Ok(())
}

// ─── Spinner ────────────────────────────────────────────────────────────────

