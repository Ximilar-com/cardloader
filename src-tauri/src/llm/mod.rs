//! LLM services asked over their APIs with the user's own key: OpenAI, Claude and OpenRouter (which passes a request
//! on to the models of many makers). A question is a prompt, the card's pictures and the JSON the answer must be in
//! (`schema`); what is asked of a card, and how an answer becomes its identification, grade or corners, is `tasks`.
//!
//! Two formats serve the three: Claude's Messages API, and OpenAI's Responses API, which OpenRouter speaks too.
//! Every reply says what it took in tokens, also one that can't be used. A conversation in which the model asks for
//! tools (the Chat page) is `talk`.

mod schema;
mod talk;
pub mod tasks;

use std::time::Duration;

use reqwest::header::RETRY_AFTER;
use reqwest::RequestBuilder;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use crate::imaging;
use crate::model::LlmService;
use crate::ximilar::http::{retry, truncate, ApiError, Failure, USER_AGENT};

pub use schema::Schema;
pub use talk::{Call, Outcome, Said, Talk, Tool};

/// Claude's API version, and the beta that answers a declined request with the model Anthropic recommends for it.
const CLAUDE_VERSION: &str = "2026-10-21";
const CLAUDE_FALLBACK: &str = "server-side-fallback-2026-07-01";
/// The models that take `fallbacks`, by how their ids start. The others are asked without it.
const FALLBACK_MODELS: &[&str] = &["claude-fable-5", "claude-opus-5", "claude-sonnet-5-5"];
/// What an answer may take, thinking included. The answers are a few hundred tokens; a lower limit cuts off models
/// that think first, and a higher one is more than some models can write.
const MAX_OUTPUT: u32 = 16_000;
/// A model that thinks takes its time.
const TIMEOUT: Duration = Duration::from_secs(300);

/// A service's refusal, or that it couldn't be reached.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{}: {detail}", service.name())]
pub struct LlmError {
    pub service: LlmService,
    pub status: Option<u16>,
    pub detail: String,
    pub failure: Failure,
    pub retry_after: Option<Duration>,
}

/// A picture sent with a question, with what it shows ("The card's front").
pub struct Picture {
    pub label: String,
    pub jpeg: Vec<u8>,
    /// Its width and height in pixels: corners are asked for and given in them.
    pub size: (u32, u32),
}

pub struct Question<'a> {
    pub prompt: String,
    pub pictures: &'a [Picture],
    /// A name for the answer's schema, for OpenAI.
    pub name: &'static str,
    pub schema: Schema,
}

/// Tokens read (the question and its pictures) and written (the answer and the thinking before it).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub input: i64,
    pub output: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    /// The answer, or why there is none (declined, cut off).
    pub answer: Result<Value, String>,
    /// The model that answered, as the service names it.
    pub model: String,
    pub usage: Usage,
}

/// A model a service offers that reads pictures and answers in a given JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlmModel {
    pub id: String,
    pub name: String,
}

#[derive(Clone)]
pub struct LlmClient {
    http: reqwest::Client,
    service: LlmService,
    model: String,
    key: String,
    base: String,
}

impl LlmClient {
    /// `base` replaces the service's own address (tests); empty = the service.
    pub fn new(service: LlmService, model: &str, key: &str, base: &str) -> Result<Self, ApiError> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(15))
            .timeout(TIMEOUT)
            // A key goes to the service it belongs to, and nowhere that sends us on to.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| ApiError::Network(e.to_string()))?;
        let base = match (base, service) {
            ("", LlmService::OpenAi) => "https://api.openai.com",
            ("", LlmService::Claude) => "https://api.anthropic.com",
            ("", LlmService::OpenRouter) => "https://openrouter.ai/api",
            (base, _) => base.trim_end_matches('/'),
        };
        Ok(LlmClient {
            http,
            service,
            model: model.trim().to_string(),
            key: key.trim().to_string(),
            base: base.to_string(),
        })
    }

    pub fn service(&self) -> LlmService {
        self.service
    }

    /// Asks the model, again after a wait while the service is busy or can't be reached.
    pub async fn ask(
        &self,
        question: &Question<'_>,
        cancel: &CancellationToken,
    ) -> Result<Reply, ApiError> {
        if self.key.is_empty() {
            return Err(ApiError::NoLlmKey(self.service));
        }
        let body = match self.service {
            LlmService::Claude => claude_body(&self.model, question),
            LlmService::OpenAi | LlmService::OpenRouter => {
                responses_body(self.service, &self.model, question)
            }
        }
        .map_err(|e| ApiError::Decode(e.to_string()))?;
        let path = match self.service {
            LlmService::Claude => "v1/messages",
            LlmService::OpenAi | LlmService::OpenRouter => "v1/responses",
        };
        let reply = retry(self.service.name(), cancel, || async {
            let mut request = self
                .authorized(self.http.post(format!("{}/{path}", self.base)))
                .header("content-type", "application/json")
                .body(body.clone());
            if self.service == LlmService::Claude && falls_back(&self.model) {
                request = request.header("anthropic-beta", CLAUDE_FALLBACK);
            }
            self.send(request).await
        })
        .await?;
        Ok(match self.service {
            LlmService::Claude => claude_reply(&reply),
            LlmService::OpenAi | LlmService::OpenRouter => responses_reply(&reply),
        })
    }

    /// The service's models that can do what is asked here, the newest first. It also tells a key that works from
    /// one that doesn't: OpenRouter lists its models to anyone, so there the key is checked first.
    pub async fn models(&self) -> Result<Vec<LlmModel>, ApiError> {
        if self.key.is_empty() && self.service != LlmService::OpenRouter {
            return Err(ApiError::NoLlmKey(self.service));
        }
        let get = |path: &str| self.authorized(self.http.get(format!("{}/{path}", self.base)));
        let list = match self.service {
            LlmService::OpenAi => self.send(get("v1/models")).await?,
            LlmService::Claude => self.send(get("v1/models?limit=1000")).await?,
            LlmService::OpenRouter => {
                if !self.key.is_empty() {
                    self.send(get("v1/key")).await?;
                }
                self.send(get("v1/models")).await?
            }
        };
        Ok(usable_models(self.service, &list))
    }

    fn authorized(&self, request: RequestBuilder) -> RequestBuilder {
        match self.service {
            LlmService::Claude => request
                .header("x-api-key", &self.key)
                .header("anthropic-version", CLAUDE_VERSION),
            _ if self.key.is_empty() => request,
            LlmService::OpenAi | LlmService::OpenRouter => request.bearer_auth(&self.key),
        }
    }

    async fn send(&self, request: RequestBuilder) -> Result<Value, ApiError> {
        let failed = |detail: String, failure| LlmError {
            service: self.service,
            status: None,
            detail,
            failure,
            retry_after: None,
        };
        let unreachable = |e: reqwest::Error| {
            // Asked again, a question that took this long would be paid for again and take as long.
            if e.is_timeout() && !e.is_connect() {
                let minutes = TIMEOUT.as_secs() / 60;
                failed(
                    format!("no answer within {minutes} minutes"),
                    Failure::Reject,
                )
            } else {
                failed(
                    format!("connection error: {}", e.without_url()),
                    Failure::Retry,
                )
            }
        };
        let response = request.send().await.map_err(unreachable)?;
        let status = response.status();
        let retry_after = response
            .headers()
            .get(RETRY_AFTER)
            .and_then(|v| v.to_str().ok()?.trim().parse().ok())
            .map(Duration::from_secs);
        let text = response.text().await.map_err(unreachable)?;
        let body: Value = serde_json::from_str(&text).unwrap_or_default();
        // OpenRouter reports what went wrong at a model's maker inside an answer that says 200.
        let error = &body["error"];
        if status.is_success() && !error.is_object() {
            if body.is_object() {
                return Ok(body);
            }
            return Err(failed(
                format!("unexpected response: {}", truncate(&text, 200)),
                Failure::Reject,
            )
            .into());
        }
        let status = match error["code"].as_u64() {
            Some(code) if status.is_success() => code as u16,
            _ if status.is_success() => 502,
            _ => status.as_u16(),
        };
        let detail = match error["message"].as_str() {
            Some(message) => format!("{} (HTTP {status})", truncate(message.trim(), 400)),
            None if text.trim().is_empty() => format!("HTTP {status}"),
            None => format!("HTTP {status}: {}", truncate(text.trim(), 200)),
        };
        Err(LlmError {
            service: self.service,
            status: Some(status),
            detail,
            failure: failure_of(status, error, retry_after.is_some()),
            retry_after,
        }
        .into())
    }
}

/// What a refusal means for the run: whether the same question may pass later, no question will pass until the user
/// does something (the key, its credit, the model), or only this card can't be asked about.
fn failure_of(status: u16, error: &Value, says_when: bool) -> Failure {
    let code = error["code"].as_str().unwrap_or_default();
    let kind = error["type"].as_str().unwrap_or_default();
    let message = error["message"].as_str().unwrap_or_default().to_lowercase();
    // OpenAI answers an empty account and a reached spending limit with 429, as it does a busy moment; Claude an
    // empty account with 400.
    let spent = [code, kind].iter().any(|c| {
        *c == "insufficient_quota"
            || *c == "credit_balance_exhausted"
            || c.ends_with("_spend_limit_exceeded")
            || c.ends_with("_usage_limit_exceeded")
    }) || (status == 400
        && ["credit balance", "spend limit", "usage limit"]
            .iter()
            .any(|w| message.contains(w)));
    // OpenRouter: this picture or text was flagged, not the account.
    let flagged = code == "content_policy_violation"
        || error["metadata"]["error_type"] == "content_policy_violation"
        || error["metadata"]["reasons"].is_array();
    match status {
        _ if spent => Failure::Auth,
        // OpenRouter holds back what running requests may cost, and says when to come back.
        402 if says_when => Failure::Retry,
        403 if flagged => Failure::Reject,
        // 404: no such model for this key. Every card would be answered the same.
        401..=404 => Failure::Auth,
        408 | 409 | 429 | 500..=599 => Failure::Retry,
        _ => Failure::Reject,
    }
}

fn falls_back(model: &str) -> bool {
    FALLBACK_MODELS.iter().any(|m| model.starts_with(m))
}

#[derive(Serialize)]
struct ClaudeBody<'a> {
    model: &'a str,
    max_tokens: u32,
    messages: Value,
    output_config: ClaudeOutput<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fallbacks: Option<&'a str>,
}

#[derive(Serialize)]
struct ClaudeOutput<'a> {
    format: ClaudeFormat<'a>,
}

#[derive(Serialize)]
struct ClaudeFormat<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    schema: &'a Schema,
}

/// A request of Claude's Messages API. Pictures come before the question, as Claude reads them best. How hard the
/// model thinks is left to the model: the levels differ between them.
fn claude_body(model: &str, q: &Question) -> serde_json::Result<String> {
    let mut content: Vec<Value> = Vec::new();
    for picture in q.pictures {
        content.push(json!({"type": "text", "text": picture.label}));
        content.push(json!({"type": "image", "source": {
            "type": "base64", "media_type": "image/jpeg", "data": imaging::b64(&picture.jpeg),
        }}));
    }
    content.push(json!({"type": "text", "text": q.prompt}));
    serde_json::to_string(&ClaudeBody {
        model,
        max_tokens: MAX_OUTPUT,
        messages: json!([{"role": "user", "content": content}]),
        output_config: ClaudeOutput {
            format: ClaudeFormat {
                kind: "json_schema",
                schema: &q.schema,
            },
        },
        fallbacks: falls_back(model).then_some("default"),
    })
}

/// What a reply of Claude's took. One that another model answered after the first declined counts every attempt:
/// each is billed, and the usage itself only counts the last.
fn claude_usage(reply: &Value) -> Usage {
    let usage = &reply["usage"];
    let tokens = |of: &Value| {
        let n = |name: &str| of[name].as_i64().unwrap_or_default();
        Usage {
            input: n("input_tokens")
                + n("cache_creation_input_tokens")
                + n("cache_read_input_tokens"),
            output: n("output_tokens"),
        }
    };
    match usage["iterations"].as_array() {
        Some(attempts) if !attempts.is_empty() => {
            attempts
                .iter()
                .map(tokens)
                .fold(Usage::default(), |all, one| Usage {
                    input: all.input + one.input,
                    output: all.output + one.output,
                })
        }
        _ => tokens(usage),
    }
}

fn claude_reply(reply: &Value) -> Reply {
    let usage = claude_usage(reply);
    let answer = match reply["stop_reason"].as_str().unwrap_or_default() {
        "refusal" => Err(declined(
            reply["stop_details"]["explanation"]
                .as_str()
                .or(reply["stop_details"]["category"].as_str()),
        )),
        "max_tokens" | "model_context_window_exceeded" => Err(CUT_OFF.into()),
        _ => {
            let text: String = reply["content"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|block| block["type"] == "text")
                .filter_map(|block| block["text"].as_str())
                .collect();
            json_of(&text)
        }
    };
    Reply {
        answer,
        model: reply["model"].as_str().unwrap_or_default().to_string(),
        usage,
    }
}

#[derive(Serialize)]
struct ResponsesBody<'a> {
    model: &'a str,
    input: Value,
    max_output_tokens: u32,
    text: ResponsesText<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    store: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provider: Option<Value>,
}

#[derive(Serialize)]
struct ResponsesText<'a> {
    format: ResponsesFormat<'a>,
}

#[derive(Serialize)]
struct ResponsesFormat<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    name: &'a str,
    strict: bool,
    schema: &'a Schema,
}

/// A request of OpenAI's Responses API, which OpenRouter takes too.
fn responses_body(service: LlmService, model: &str, q: &Question) -> serde_json::Result<String> {
    let router = service == LlmService::OpenRouter;
    let mut content = vec![json!({"type": "input_text", "text": q.prompt})];
    for picture in q.pictures {
        content.push(json!({"type": "input_text", "text": picture.label}));
        content.push(json!({"type": "input_image",
            "image_url": format!("data:image/jpeg;base64,{}", imaging::b64(&picture.jpeg))}));
    }
    // OpenRouter asks for the text first, then the pictures; OpenAI's own models take either.
    serde_json::to_string(&ResponsesBody {
        model,
        input: json!([{"role": "user", "content": content}]),
        max_output_tokens: MAX_OUTPUT,
        text: ResponsesText {
            format: ResponsesFormat {
                kind: "json_schema",
                name: q.name,
                strict: true,
                schema: &q.schema,
            },
        },
        // OpenAI keeps a response for 30 days unless told not to; nothing here asks for it again.
        store: (!router).then_some(false),
        // Only makers that answer in the JSON asked for.
        provider: router.then(|| json!({"require_parameters": true})),
    })
}

fn responses_reply(reply: &Value) -> Reply {
    let n = |name: &str| reply["usage"][name].as_i64().unwrap_or_default();
    let parts = || {
        reply["output"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|item| item["type"] == "message")
            .filter_map(|item| item["content"].as_array())
            .flatten()
    };
    let refusal = parts().find_map(|part| part["refusal"].as_str());
    let answer = if let Some(why) = refusal {
        Err(declined(Some(why)))
    } else if reply["status"] == "incomplete" {
        Err(match reply["incomplete_details"]["reason"].as_str() {
            Some("content_filter") => declined(None),
            _ => CUT_OFF.into(),
        })
    } else {
        let text: String = parts().filter_map(|part| part["text"].as_str()).collect();
        json_of(&text)
    };
    Reply {
        answer,
        model: reply["model"].as_str().unwrap_or_default().to_string(),
        usage: Usage {
            input: n("input_tokens"),
            output: n("output_tokens"),
        },
    }
}

const CUT_OFF: &str = "the answer was cut off (too long)";

fn declined(why: Option<&str>) -> String {
    match why.map(str::trim).filter(|w| !w.is_empty()) {
        Some(why) => format!("declined to answer: {}", truncate(why, 300)),
        None => "declined to answer".into(),
    }
}

/// The JSON object in a model's text: some makers' models put words or a code fence around it.
fn json_of(text: &str) -> Result<Value, String> {
    let object = text
        .find('{')
        .zip(text.rfind('}'))
        .and_then(|(start, end)| text.get(start..=end))
        .ok_or("gave no answer")?;
    serde_json::from_str(object).map_err(|_| "the answer isn't in the form asked for".to_string())
}

/// OpenAI's reasoning models: o3, o4-mini.
fn is_o_series(id: &str) -> bool {
    id.strip_prefix('o')
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// The models of a service's list that read pictures and answer in a given JSON. OpenAI's list says nothing about a
/// model but its id, so there the ones made for something else are left out by name.
fn usable_models(service: LlmService, list: &Value) -> Vec<LlmModel> {
    const OTHER_USES: &[&str] = &[
        "audio",
        "realtime",
        "image",
        "tts",
        "transcribe",
        "search",
        "instruct",
        "embedding",
        "codex",
        "deep-research",
        // From before pictures and answers in a given JSON.
        "gpt-3",
        "gpt-4-",
    ];
    let mut found: Vec<&Value> = list["data"].as_array().into_iter().flatten().collect();
    if service == LlmService::OpenAi {
        found.sort_by_key(|m| std::cmp::Reverse(m["created"].as_i64()));
    }
    let has =
        |list: &Value, word: &str| list.as_array().is_some_and(|l| l.iter().any(|v| v == word));
    found
        .into_iter()
        .filter_map(|m| {
            let id = m["id"].as_str()?;
            let (fits, name) = match service {
                LlmService::OpenAi => (
                    (id.starts_with("gpt-") && id != "gpt-4" || is_o_series(id))
                        && !OTHER_USES.iter().any(|w| id.contains(w)),
                    None,
                ),
                LlmService::Claude => (
                    m["capabilities"]["image_input"]["supported"] == true
                        && m["capabilities"]["structured_outputs"]["supported"] == true,
                    m["display_name"].as_str(),
                ),
                // `:batch` variants answer within a day.
                LlmService::OpenRouter => (
                    has(&m["architecture"]["input_modalities"], "image")
                        && has(&m["supported_parameters"], "structured_outputs")
                        && !id.ends_with(":batch"),
                    m["name"].as_str(),
                ),
            };
            fits.then(|| LlmModel {
                id: id.to_string(),
                name: name.unwrap_or(id).to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests;
