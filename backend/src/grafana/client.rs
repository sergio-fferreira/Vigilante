use base64::prelude::*;
use http::{HeaderMap, HeaderValue};
use reqwest::{Client, header};
use serde_json::Value;

use crate::{
    config::vigilante::Auth,
    grafana::models::{QueryResponse, UserResponse},
};

const GRAFANA_URL: &str = "http://localhost:3000";

#[derive(Clone)]
pub struct GrafanaClient {
    client: Client,
}

impl GrafanaClient {
    pub fn new(auth_config: &Auth) -> Result<Self, anyhow::Error> {
        let mut headers = HeaderMap::new();

        let mut auth_value = match auth_config {
            Auth::Basic { username, password } => {
                let unencoded_creds = format!("{}:{}", username, password);
                let encoded_creds = BASE64_STANDARD.encode(unencoded_creds);
                HeaderValue::from_str(&format!("Basic {}", encoded_creds))?
            }
            Auth::Bearer { token } => HeaderValue::from_str(&format!("Bearer {}", token))?,
        };

        auth_value.set_sensitive(true);
        headers.insert(header::AUTHORIZATION, auth_value);

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        Ok(Self { client })
    }

    pub async fn query(&self, json: &Value) -> Result<QueryResponse, anyhow::Error> {
        let url = format!("{GRAFANA_URL}/api/ds/query");

        let response = self
            .client
            .post(url)
            .json(json)
            .send()
            .await?
            .json()
            .await?;

        Ok(response)
    }

    pub async fn users(&self) -> Result<Vec<UserResponse>, anyhow::Error> {
        let url = format!("{GRAFANA_URL}/api/users");

        let response = self.client.get(url).send().await?.json().await?;

        Ok(response)
    }
}
