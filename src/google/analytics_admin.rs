/// Google Analytics Admin API — property discovery
use serde::{Deserialize, Serialize};

use crate::errors::Result;

use super::parse_google_response;

const BASE: &str = "https://analyticsadmin.googleapis.com/v1beta";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ga4Property {
    /// Full resource name, e.g. "properties/123456789"
    pub name: String,
    /// Human-readable display name
    pub display_name: String,
    /// Parent account resource name
    pub account: String,
}

/// Fetches all GA4 properties accessible with the given access token.
pub async fn list_properties(access_token: &str) -> Result<Vec<Ga4Property>> {
    let client = super::http_client();
    let url = format!("{BASE}/accountSummaries");

    let mut properties = Vec::new();
    // 200 is the maximum page size; without it the API returns 50 accounts
    let mut query = vec![("pageSize", "200".to_string())];

    loop {
        let response = super::send_with_retry(|| {
            client.get(&url).query(&query).bearer_auth(access_token)
        }).await?;
        let body = parse_google_response(response).await?;

        properties.extend(properties_on_page(&body));

        match next_page_token(&body) {
            Some(token) => {
                query.truncate(1);
                query.push(("pageToken", token));
            }
            None => return Ok(properties),
        }
    }
}

fn next_page_token(body: &serde_json::Value) -> Option<String> {
    body["nextPageToken"].as_str().filter(|t| !t.is_empty()).map(String::from)
}

fn properties_on_page(body: &serde_json::Value) -> Vec<Ga4Property> {
    let mut properties = Vec::new();

    if let Some(summaries) = body["accountSummaries"].as_array() {
        for account in summaries {
            let account_name = account["name"].as_str().unwrap_or("").to_string();

            if let Some(props) = account["propertySummaries"].as_array() {
                for prop in props {
                    let name = prop["property"].as_str().unwrap_or("").to_string();
                    let display_name = prop["displayName"].as_str().unwrap_or(&name).to_string();
                    if !name.is_empty() {
                        properties.push(Ga4Property {
                            name,
                            display_name,
                            account: account_name.clone(),
                        });
                    }
                }
            }
        }
    }

    properties
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_page_yields_its_properties_and_the_next_token() {
        let body = json!({
            "accountSummaries": [{
                "name": "accountSummaries/1",
                "propertySummaries": [
                    { "property": "properties/10", "displayName": "Shop" },
                    { "property": "properties/11" },
                ],
            }],
            "nextPageToken": "abc",
        });

        let names: Vec<String> = properties_on_page(&body).into_iter().map(|p| p.display_name).collect();
        assert_eq!(names, ["Shop", "properties/11"]);
        assert_eq!(next_page_token(&body).as_deref(), Some("abc"));
        assert_eq!(next_page_token(&json!({})), None);
        assert_eq!(next_page_token(&json!({ "nextPageToken": "" })), None);
    }
}
