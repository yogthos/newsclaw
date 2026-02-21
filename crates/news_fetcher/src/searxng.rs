use anyhow::{Context, Result};
use reqwest::Client;
use url::Url;

use crate::types::{SearchResult, SearxngResponse};

pub struct SearxngClient {
    base_url: Url,
    client: Client,
}

impl SearxngClient {
    pub fn new(base_url: &str) -> Result<Self> {
        let base_url = Url::parse(base_url).context("invalid SearXNG base URL")?;
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()?;
        Ok(Self { base_url, client })
    }

    pub async fn search(&self, query: &str, max_results: usize) -> Result<Vec<SearchResult>> {
        let mut url = self.base_url.clone();
        url.set_path("/search");
        url.query_pairs_mut()
            .append_pair("q", query)
            .append_pair("format", "json")
            .append_pair("categories", "news,general")
            .append_pair("time_range", "week")
            .append_pair("language", "en");

        tracing::debug!(%url, "querying SearXNG");

        let resp: SearxngResponse = self
            .client
            .get(url)
            .send()
            .await
            .context("SearXNG request failed")?
            .error_for_status()
            .context("SearXNG returned error status")?
            .json()
            .await
            .context("failed to parse SearXNG response")?;

        Ok(resp.results.into_iter().take(max_results).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_search_returns_results() {
        let mock_server = MockServer::start().await;

        let body = serde_json::json!({
            "query": "test query",
            "number_of_results": 2,
            "results": [
                {
                    "title": "Test Article 1",
                    "url": "https://example.com/1",
                    "snippet": "First test result",
                    "engine": "google",
                    "score": 1.0
                },
                {
                    "title": "Test Article 2",
                    "url": "https://example.com/2",
                    "snippet": "Second test result",
                    "engine": "bing",
                    "score": 0.8
                }
            ]
        });

        Mock::given(method("GET"))
            .and(path("/search"))
            .and(query_param("q", "test query"))
            .and(query_param("format", "json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&body))
            .mount(&mock_server)
            .await;

        let client = SearxngClient::new(&mock_server.uri()).unwrap();
        let results = client.search("test query", 10).await.unwrap();

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].title, "Test Article 1");
        assert_eq!(results[1].url, "https://example.com/2");
    }

    #[tokio::test]
    async fn test_search_respects_max_results() {
        let mock_server = MockServer::start().await;

        let body = serde_json::json!({
            "query": "test",
            "number_of_results": 3,
            "results": [
                {"title": "A", "url": "https://a.com", "snippet": "a"},
                {"title": "B", "url": "https://b.com", "snippet": "b"},
                {"title": "C", "url": "https://c.com", "snippet": "c"}
            ]
        });

        Mock::given(method("GET"))
            .and(path("/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&body))
            .mount(&mock_server)
            .await;

        let client = SearxngClient::new(&mock_server.uri()).unwrap();
        let results = client.search("test", 2).await.unwrap();

        assert_eq!(results.len(), 2);
    }

    #[tokio::test]
    async fn test_search_handles_server_error() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/search"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        let client = SearxngClient::new(&mock_server.uri()).unwrap();
        let result = client.search("test", 10).await;

        assert!(result.is_err());
    }
}
