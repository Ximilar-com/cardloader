//! Calls to eBay's REST APIs for the connected seller: bearer token, marketplace and language headers, and
//! eBay's error format (`errors[]`). Failures are classified like Ximilar's (`ApiError::failure`).

use std::time::Duration;

use reqwest::Method;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::sites::{site_of, Site};
use super::Hosts;
use crate::settings::EbaySettings;
use crate::ximilar::http::{detail, retry, truncate, ApiError, USER_AGENT};

pub fn http() -> Result<reqwest::Client, ApiError> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| ApiError::Network(e.to_string()))
}

#[derive(Clone)]
pub struct EbayClient {
    http: reqwest::Client,
    hosts: Hosts,
    token: String,
    market: &'static Site,
    /// The site requests go to (`X-EBAY-C-MARKETPLACE-ID`) and its language: the selling marketplace, unless a
    /// search names another (`on`).
    site: &'static str,
    language: &'static str,
}

impl EbayClient {
    pub fn new(cfg: &EbaySettings, token: &str) -> Result<Self, ApiError> {
        Ok(EbayClient {
            http: http()?,
            hosts: Hosts::of(cfg),
            token: token.to_string(),
            market: site_of(&cfg.marketplace),
            site: site_of(&cfg.marketplace).id,
            language: site_of(&cfg.marketplace).language,
        })
    }

    /// The same client selling on another site: the setup of one not saved yet.
    pub fn selling_on(&self, site: &'static Site) -> EbayClient {
        EbayClient {
            market: site,
            site: site.id,
            language: site.language,
            ..self.clone()
        }
    }

    /// The same client for another eBay site (searches: `sites::SITES`).
    pub fn on(&self, site: &'static str, language: &'static str) -> EbayClient {
        EbayClient {
            site,
            language,
            ..self.clone()
        }
    }

    pub fn hosts(&self) -> &Hosts {
        &self.hosts
    }

    pub fn marketplace(&self) -> &'static str {
        self.market.id
    }

    /// One request, no retries. `path` is relative to the API host unless it is an absolute URL.
    pub async fn request(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
    ) -> Result<Value, ApiError> {
        read(self.send(method, path, query, body).await, false).await
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
    ) -> reqwest::Result<reqwest::Response> {
        let url = if path.starts_with("http") {
            path.to_string()
        } else {
            format!("{}/{}", self.hosts.api, path.trim_start_matches('/'))
        };
        let mut req = self
            .http
            .request(method, url)
            .bearer_auth(&self.token)
            .header("X-EBAY-C-MARKETPLACE-ID", self.site)
            .header("Accept-Language", self.language)
            .query(query);
        if let Some(body) = body {
            req = req.header("Content-Language", self.language).json(body);
        }
        req.send().await
    }

    /// `request`, retried while the failure is transient.
    pub async fn call(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
        cancel: &CancellationToken,
    ) -> Result<Value, ApiError> {
        retry(path, cancel, || {
            self.request(method.clone(), path, &[], body)
        })
        .await
    }

    /// `call` for a bulk method, which answers for each entry in `responses`. eBay sends those with HTTP 400 when
    /// every entry failed (one card published alone, say), and they are still the answer: each card's own reason.
    pub async fn call_bulk(
        &self,
        path: &str,
        body: &Value,
        cancel: &CancellationToken,
    ) -> Result<Value, ApiError> {
        retry(path, cancel, || async {
            read(self.send(Method::POST, path, &[], Some(body)).await, true).await
        })
        .await
    }

    /// Uploads a picture to eBay (Media API); returns its URL for `product.imageUrls`.
    pub async fn upload_image(
        &self,
        jpeg: Vec<u8>,
        cancel: &CancellationToken,
    ) -> Result<String, ApiError> {
        let url = format!(
            "{}/commerce/media/v1_beta/image/create_image_from_file",
            self.hosts.media
        );
        let created = retry("create_image_from_file", cancel, || {
            let part = reqwest::multipart::Part::bytes(jpeg.clone())
                .file_name("card.jpg")
                .mime_str("image/jpeg")
                .expect("a valid mime type");
            let req = self
                .http
                .post(&url)
                .bearer_auth(&self.token)
                .multipart(reqwest::multipart::Form::new().part("image", part));
            async move { read(req.send().await, false).await }
        })
        .await?;
        created["imageUrl"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| ApiError::Decode("eBay sent no picture URL".into()))
    }
}

/// The answer's JSON. `per_entry`: a refusal that answers for each entry of a bulk call is an answer too.
async fn read(
    sent: reqwest::Result<reqwest::Response>,
    per_entry: bool,
) -> Result<Value, ApiError> {
    let resp = sent.map_err(|e| ApiError::Network(e.to_string()))?;
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;
    if !status.is_success() {
        if per_entry && status.is_client_error() {
            if let Ok(body) = serde_json::from_str::<Value>(&text) {
                if body["responses"].is_array() {
                    return Ok(body);
                }
            }
        }
        return Err(ApiError::Status {
            status: status.as_u16(),
            detail: detail(status, &text),
        });
    }
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(&text)
        .map_err(|e| ApiError::Decode(format!("{e}: {}", truncate(&text, 200))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn sends_token_and_marketplace_and_explains_errors() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/sell/inventory/v1/offer"))
            .and(header("Authorization", "Bearer access"))
            .and(header("X-EBAY-C-MARKETPLACE-ID", "EBAY_US"))
            .and(header("Content-Language", "en-US"))
            .respond_with(ResponseTemplate::new(400).set_body_json(serde_json::json!(
                {"errors": [{"errorId": 25005, "message": "Invalid category."}]}
            )))
            .mount(&server)
            .await;
        let cfg = EbaySettings {
            api_base: server.uri(),
            ..Default::default()
        };
        let client = EbayClient::new(&cfg, "access").unwrap();
        let err = client
            .call(
                Method::POST,
                "sell/inventory/v1/offer",
                Some(&serde_json::json!({})),
                &CancellationToken::new(),
            )
            .await
            .unwrap_err();
        assert_eq!(err.to_string(), "HTTP 400: Invalid category. (25005)");
    }

    #[tokio::test]
    async fn a_bulk_call_refused_for_every_entry_still_answers_for_each() {
        let server = MockServer::start().await;
        let refused = serde_json::json!({"responses": [{"statusCode": 400, "offerId": "7",
            "errors": [{"errorId": 25002, "message": "Herstellungsjahr enthält einen ungültigen Wert."}]}]});
        Mock::given(method("POST"))
            .and(path("/sell/inventory/v1/bulk_publish_offer"))
            .respond_with(ResponseTemplate::new(400).set_body_json(&refused))
            .mount(&server)
            .await;
        // A refusal of the call itself has no entries and stays an error.
        Mock::given(method("POST"))
            .and(path("/sell/inventory/v1/bulk_create_offer"))
            .respond_with(ResponseTemplate::new(400).set_body_json(serde_json::json!(
                {"errors": [{"errorId": 25709, "message": "Invalid value for requests."}]}
            )))
            .mount(&server)
            .await;
        let cfg = EbaySettings {
            api_base: server.uri(),
            ..Default::default()
        };
        let client = EbayClient::new(&cfg, "access").unwrap();
        let body = serde_json::json!({"requests": [{"offerId": "7"}]});
        let cancel = CancellationToken::new();
        let answer = client
            .call_bulk("sell/inventory/v1/bulk_publish_offer", &body, &cancel)
            .await
            .unwrap();
        assert_eq!(answer, refused);
        let err = client
            .call_bulk("sell/inventory/v1/bulk_create_offer", &body, &cancel)
            .await
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "HTTP 400: Invalid value for requests. (25709)"
        );
        // The same refusal read as one answer is the whole body, which no card could show.
        let err = client
            .call(
                Method::POST,
                "sell/inventory/v1/bulk_publish_offer",
                Some(&body),
                &cancel,
            )
            .await
            .unwrap_err();
        assert!(err.to_string().starts_with("HTTP 400: {"), "{err}");
    }
}
