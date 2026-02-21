use anyhow::{Context, Result};
use chrono::Utc;
use reqwest::Client;

use crate::types::Article;

pub struct ArticleScraper {
    client: Client,
}

impl ArticleScraper {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Mozilla/5.0 (compatible; Newsclaw/0.1; +https://github.com/newsclaw)")
            .build()
            .expect("failed to build HTTP client");
        Self { client }
    }

    pub async fn scrape(&self, url: &str) -> Result<Article> {
        tracing::debug!(%url, "scraping article");

        let resp = self
            .client
            .get(url)
            .send()
            .await
            .context("failed to fetch article")?
            .error_for_status()
            .context("article fetch returned error status")?;

        let final_url = resp.url().to_string();
        let html = resp.text().await.context("failed to read article body")?;

        let mut cursor = std::io::Cursor::new(html.as_bytes());
        let extracted = readability::extractor::extract(&mut cursor, &final_url.parse()?)
            .context("readability extraction failed")?;

        let content = extracted.text;
        let word_count = content.split_whitespace().count();

        Ok(Article {
            url: final_url,
            title: extracted.title,
            content,
            word_count,
            extracted_at: Utc::now(),
        })
    }
}

impl Default for ArticleScraper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_scrape_extracts_article() {
        let mock_server = MockServer::start().await;

        let html = r#"
        <html>
        <head><title>Test Article Title</title></head>
        <body>
            <article>
                <h1>Test Article Title</h1>
                <p>This is the main content of the test article. It contains enough
                text to be recognized as meaningful content by the readability
                extraction algorithm. We need several sentences to make this work
                properly.</p>
                <p>Another paragraph with more substantial content to ensure the
                extraction algorithm has enough material to work with. The article
                discusses important topics that are relevant to news intelligence
                gathering and analysis.</p>
            </article>
        </body>
        </html>
        "#;

        Mock::given(method("GET"))
            .and(path("/article"))
            .respond_with(ResponseTemplate::new(200).set_body_string(html))
            .mount(&mock_server)
            .await;

        let scraper = ArticleScraper::new();
        let article = scraper
            .scrape(&format!("{}/article", mock_server.uri()))
            .await
            .unwrap();

        assert!(!article.title.is_empty());
        assert!(article.word_count > 0);
        assert!(!article.content.is_empty());
    }

    #[tokio::test]
    async fn test_scrape_handles_404() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/missing"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&mock_server)
            .await;

        let scraper = ArticleScraper::new();
        let result = scraper
            .scrape(&format!("{}/missing", mock_server.uri()))
            .await;

        assert!(result.is_err());
    }
}
