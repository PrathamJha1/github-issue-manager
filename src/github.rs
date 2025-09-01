use reqwest::Client;
use serde::Deserialize;
use anyhow::Result;

#[derive(Debug, Deserialize)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub state: String,
}

pub struct GitHubClient {
    client: Client,
    token: String,
}

impl GitHubClient {
    pub fn new(token: String) -> Self {
        Self {
            client: Client::new(),
            token,
        }
    }

    pub async fn list_issues(&self, repo: &str) -> Result<Vec<Issue>> {
        let url = format!("https://api.github.com/repos/{}/issues", repo);
        let resp = self.client
            .get(&url)
            .header("Authorization", format!("token {}", self.token))
            .header("User-Agent", "ghm-cli")
            .send()
            .await?
            .json::<Vec<Issue>>()
            .await?;
        Ok(resp)
    }
}
