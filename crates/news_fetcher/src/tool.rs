use anyhow::{Context, Result};
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::Value;

use crate::scraper::ArticleScraper;
use crate::searxng::SearxngClient;

/// ZeroClaw Tool trait -- mirrors the upstream interface.
/// Each tool has a name, description, parameter schema, and async execute method.
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> Value;
    async fn execute(&self, args: Value) -> Result<Value>;
}

// ---------------------------------------------------------------------------
// NewsSearchTool
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct SearchArgs {
    query: String,
    #[serde(default = "default_max_results")]
    max_results: usize,
}

fn default_max_results() -> usize {
    5
}

pub struct NewsSearchTool {
    client: SearxngClient,
}

impl NewsSearchTool {
    pub fn new(searxng_base_url: &str) -> Result<Self> {
        let client = SearxngClient::new(searxng_base_url)?;
        Ok(Self { client })
    }
}

#[async_trait]
impl Tool for NewsSearchTool {
    fn name(&self) -> &str {
        "news_search"
    }

    fn description(&self) -> &str {
        "Search for news articles via SearXNG. Returns titles, URLs, and snippets."
    }

    fn parameters(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Search query for news articles"
                },
                "max_results": {
                    "type": "integer",
                    "description": "Maximum number of results to return (default: 5)",
                    "default": 5
                }
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, args: Value) -> Result<Value> {
        let args: SearchArgs =
            serde_json::from_value(args).context("invalid arguments for news_search")?;

        let results = self.client.search(&args.query, args.max_results).await?;
        serde_json::to_value(&results).context("failed to serialize search results")
    }
}

// ---------------------------------------------------------------------------
// NewsScrapeTool
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct ScrapeArgs {
    url: String,
}

pub struct NewsScrapeTool {
    scraper: ArticleScraper,
}

impl NewsScrapeTool {
    pub fn new() -> Self {
        Self {
            scraper: ArticleScraper::new(),
        }
    }
}

impl Default for NewsScrapeTool {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Tool for NewsScrapeTool {
    fn name(&self) -> &str {
        "news_scrape"
    }

    fn description(&self) -> &str {
        "Scrape and extract the full text content of a news article from its URL."
    }

    fn parameters(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "URL of the article to scrape"
                }
            },
            "required": ["url"]
        })
    }

    async fn execute(&self, args: Value) -> Result<Value> {
        let args: ScrapeArgs =
            serde_json::from_value(args).context("invalid arguments for news_scrape")?;

        let article = self.scraper.scrape(&args.url).await?;
        serde_json::to_value(&article).context("failed to serialize article")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_names() {
        let search = NewsSearchTool {
            client: SearxngClient::new("http://localhost:8888").unwrap(),
        };
        assert_eq!(search.name(), "news_search");

        let scrape = NewsScrapeTool::new();
        assert_eq!(scrape.name(), "news_scrape");
    }

    #[test]
    fn test_tool_parameters_schema() {
        let search = NewsSearchTool {
            client: SearxngClient::new("http://localhost:8888").unwrap(),
        };
        let params = search.parameters();
        assert_eq!(params["type"], "object");
        assert!(params["properties"]["query"].is_object());

        let scrape = NewsScrapeTool::new();
        let params = scrape.parameters();
        assert_eq!(params["type"], "object");
        assert!(params["properties"]["url"].is_object());
    }

    #[tokio::test]
    async fn test_search_rejects_invalid_args() {
        let search = NewsSearchTool {
            client: SearxngClient::new("http://localhost:8888").unwrap(),
        };
        let result = search.execute(serde_json::json!({})).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_scrape_rejects_invalid_args() {
        let scrape = NewsScrapeTool::new();
        let result = scrape.execute(serde_json::json!({})).await;
        assert!(result.is_err());
    }
}
