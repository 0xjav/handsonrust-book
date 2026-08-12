use reqwest::StatusCode;
use serde_json::Value;
use thiserror::Error;

#[derive(Clone)]
pub struct DuneClient {
    http: reqwest::Client,
    api_key: String,
    base_url: String,
}

#[derive(Debug, Error)]
pub enum DuneError {
    #[error("Dune returned HTTP {status}: {body}")]
    Api { status: StatusCode, body: String },
    #[error("could not contact Dune: {0}")]
    Transport(#[from] reqwest::Error),
}

impl DuneClient {
    pub fn new(api_key: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            api_key,
            base_url: "https://api.dune.com/api/v1".into(),
        }
    }

    pub async fn latest_query_result(&self, query_id: u64) -> Result<Value, DuneError> {
        let response = self
            .http
            .get(format!("{}/query/{query_id}/results", self.base_url))
            .header("X-Dune-API-Key", &self.api_key)
            .send()
            .await?;
        let status = response.status();
        if !status.is_success() {
            return Err(DuneError::Api {
                status,
                body: response.text().await?,
            });
        }
        Ok(response.json().await?)
    }
}
