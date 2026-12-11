use anyhow::{Context, Result, anyhow, ensure};
use serde::Deserialize;
use serde_json::Value;
use url::Url;

pub struct Target {
    pub url: Url,
    response: Option<reqwest::Response>,
}

impl Target {
    async fn init(&mut self) -> Result<()> {
        if let None = self.response {
            self.response = Some(reqwest::get(self.url.clone()).await?);
        }

        Ok(())
    }
    pub async fn content_length(&mut self) -> Result<u64> {
        self.init().await?;
        self.response
            .as_ref()
            .unwrap()
            .content_length()
            .ok_or(anyhow!("Unable to get content length"))
    }

    pub fn response(&mut self) -> Option<&mut reqwest::Response> {
        self.response.as_mut()
    }
}

#[derive(Deserialize)]
struct ApiResponse {
    targets: Vec<Value>,
}

impl ApiResponse {
    fn parse_targets(body: &[u8]) -> Result<Vec<Target>> {
        let response: Self =
            serde_json::from_slice(body).context("Invalid Fast.com host response")?;
        let targets = response
            .targets
            .into_iter()
            .filter_map(|target| {
                let url = Url::parse(target.get("url")?.as_str()?).ok()?;
                (matches!(url.scheme(), "http" | "https") && url.has_host()).then_some(Target {
                    url,
                    response: None,
                })
            })
            .collect::<Vec<_>>();
        ensure!(
            !targets.is_empty(),
            "Fast.com returned no usable download URLs"
        );
        Ok(targets)
    }
}

pub struct Api {
    client: reqwest::Client,
}

impl Api {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    pub async fn get_hosts(&self) -> Result<Vec<Target>> {
        let url = "https://api.fast.com/netflix/speedtest/v2";
        let params = [
            ("https", "false"),
            ("token", "YXNkZmFzZGxmbnNkYWZoYXNkZmhrYWxm"),
        ];
        let response = self.client.get(url).query(&params).send().await?;
        let body = response.error_for_status()?.bytes().await?;
        ApiResponse::parse_targets(&body)
    }
}
