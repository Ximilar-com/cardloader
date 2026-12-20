//! A conversation in which the model may ask for tools: what the Chat page's assistant is asked with (`crate::chat`).
//! One request is one step: the model answers, or names the tools it wants run, whose results go back with the next
//! request.
//!
//! The same two formats as a question about a card: Claude's Messages API (`tool_use` and `tool_result` blocks), and
//! the Responses API for OpenAI and OpenRouter (`function_call` and `function_call_output` items). What a service
//! answered goes back to it as it came (`Said::Model`): Claude's thinking blocks and OpenAI's reasoning items are
//! only good unchanged, behind a beginning that is unchanged too.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use super::{
    claude_usage, declined, falls_back, LlmClient, Usage, CLAUDE_FALLBACK, CUT_OFF, MAX_OUTPUT,
};
use crate::model::LlmService;
use crate::ximilar::http::{retry, ApiError};

/// A tool the model may ask for. Its arguments are an object of this JSON schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub schema: Value,
}

/// A tool the model asks for, under the id its result must name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Call {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

/// What a tool answered: its text, and its pictures as base64 JPEGs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub id: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<String>,
    /// The tool failed, or wasn't run: the text says why.
    #[serde(default)]
    pub failed: bool,
}

/// What was said in a conversation, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    User(String),
    /// A reply as its service gave it (`Turn::raw`).
    Model(Value),
    /// The results of the reply before it, one for each of its calls.
    Results(Vec<Outcome>),
}

pub struct Talk<'a> {
    /// What the model is told before anything is said.
    pub system: &'a str,
    pub tools: &'a [Tool],
    pub said: &'a [Said],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    /// The reply as the service gave it, to go back unchanged with the next request.
    pub raw: Value,
    pub text: String,
    /// The tools it asks for; none = it has answered.
    pub calls: Vec<Call>,
    /// Why the reply can't be used (declined, cut off). Such a reply isn't sent back.
    pub failed: Option<String>,
    pub model: String,
    pub usage: Usage,
}

/// What OpenAI and OpenRouter are told with the pictures of tools' results, which a result itself can't hold there.
const PICTURES: &str = "The pictures the tools returned, in the order their results name them:";

impl LlmClient {
    /// The model's next reply in a conversation, asked again after a wait while the service is busy.
    pub async fn converse(
        &self,
        talk: &Talk<'_>,
        cancel: &CancellationToken,
    ) -> Result<Turn, ApiError> {
        if self.key.is_empty() {
            return Err(ApiError::NoLlmKey(self.service));
        }
        match self.service {
            LlmService::Claude => {
                let body = claude_talk(&self.model, talk);
                Ok(claude_turn(&self.post("v1/messages", body, cancel).await?))
            }
            LlmService::OpenRouter => {
                let body = responses_talk(&self.model, talk, true, false);
                Ok(responses_turn(
                    &self.post("v1/responses", body, cancel).await?,
                ))
            }
            LlmService::OpenAi => {
                // Nothing is stored at OpenAI, so a model that thinks gets its thinking back encrypted, and one
                // that doesn't refuses to be asked for any. The model's id is all that says which it is: when the
                // request is refused as it is, the other way is tried before the refusal counts.
                let thinks = reasons(&self.model);
                let ask = |thinks| {
                    let body = responses_talk(&self.model, talk, false, thinks);
                    self.post("v1/responses", body, cancel)
                };
                match ask(thinks).await {
                    Err(refused) if refused.status() == Some(400) => match ask(!thinks).await {
                        Ok(reply) => Ok(responses_turn(&reply)),
                        Err(_) => Err(refused),
                    },
                    reply => Ok(responses_turn(&reply?)),
                }
            }
        }
    }

    async fn post(
        &self,
        path: &str,
        body: Value,
        cancel: &CancellationToken,
    ) -> Result<Value, ApiError> {
        let body = body.to_string();
        retry(self.service.name(), cancel, || async {
            let mut request = self
                .authorized(self.http.post(format!("{}/{path}", self.base)))
                .header("content-type", "application/json")
                .body(body.clone());
            if self.service == LlmService::Claude && falls_back(&self.model) {
                request = request.header("anthropic-beta", CLAUDE_FALLBACK);
            }
            self.send(request).await
        })
        .await
    }
}

/// OpenAI's models that think before they answer, by their ids: all but GPT-4 and older and the chat models. An id
/// that says nothing is taken to think. A model that doesn't refuses the request, which then goes the other way;
/// one that does, asked without, would lose its thinking between the steps and say nothing of it.
fn reasons(model: &str) -> bool {
    let major = model
        .strip_prefix("gpt-")
        .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|digits| digits.parse::<u32>().ok());
    !model.contains("chat") && major.is_none_or(|major| major >= 5)
}

fn joined<'a>(parts: impl Iterator<Item = &'a str>) -> String {
    parts
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A result's text as a service takes it: never empty.
fn told(outcome: &Outcome) -> &str {
    match outcome.text.trim() {
        "" => "done",
        text => text,
    }
}

// ---- Claude -----------------------------------------------------------------------------------------

/// A request of Claude's Messages API. The beginning (the tools, the instructions, what was said so far) is the same
/// from step to step, so it is marked for the cache: each step reads it again at a fraction of the price.
fn claude_talk(model: &str, talk: &Talk) -> Value {
    let tools: Vec<Value> = talk
        .tools
        .iter()
        .map(|t| json!({"name": t.name, "description": t.description, "input_schema": t.schema}))
        .collect();
    let messages: Vec<Value> = talk
        .said
        .iter()
        .map(|said| match said {
            Said::User(text) => {
                json!({"role": "user", "content": [{"type": "text", "text": text}]})
            }
            Said::Model(raw) => json!({"role": "assistant", "content": claude_echo(raw)}),
            Said::Results(outcomes) => json!({
                "role": "user",
                "content": outcomes.iter().map(claude_result).collect::<Vec<_>>(),
            }),
        })
        .collect();
    let mut body = json!({
        "model": model,
        "max_tokens": MAX_OUTPUT,
        "system": talk.system,
        "tools": tools,
        "cache_control": {"type": "ephemeral"},
        "messages": messages,
    });
    if falls_back(model) {
        body["fallbacks"] = json!("default");
    }
    body
}

fn claude_result(outcome: &Outcome) -> Value {
    let mut content = vec![json!({"type": "text", "text": told(outcome)})];
    content.extend(outcome.pictures.iter().map(|picture| {
        json!({"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": picture}})
    }));
    let mut result = json!({"type": "tool_result", "tool_use_id": outcome.id, "content": content});
    if outcome.failed {
        result["is_error"] = json!(true);
    }
    result
}

/// Where what counts of a reply begins: after the last `fallback` block, when another model finished a reply the
/// first one declined.
fn after_fallback(blocks: &[Value]) -> usize {
    blocks
        .iter()
        .rposition(|block| block["type"] == "fallback")
        .map_or(0, |boundary| boundary + 1)
}

/// A reply of Claude's as it is sent back: unchanged, but for one a second model finished. Of what the first wrote
/// before the `fallback` block only the text may come back, and the block stays where it is (Anthropic's rule).
fn claude_echo(raw: &Value) -> Value {
    let blocks = raw.as_array().map(Vec::as_slice).unwrap_or_default();
    let counts = after_fallback(blocks);
    let its_own = |block: &Value| {
        matches!(
            block["type"].as_str(),
            Some("thinking" | "redacted_thinking" | "tool_use")
        )
    };
    Value::Array(
        blocks
            .iter()
            .enumerate()
            .filter(|(at, block)| at + 1 >= counts || !its_own(block))
            .map(|(_, block)| block.clone())
            .collect(),
    )
}

fn claude_turn(reply: &Value) -> Turn {
    let blocks = reply["content"].as_array().cloned().unwrap_or_default();
    let said = &blocks[after_fallback(&blocks)..];
    let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
    let calls = said
        .iter()
        .filter(|block| block["type"] == "tool_use")
        .map(|block| Call {
            id: text(&block["id"]),
            name: text(&block["name"]),
            arguments: block["input"].clone(),
        })
        .collect();
    let failed = match reply["stop_reason"].as_str().unwrap_or_default() {
        "refusal" => Some(declined(
            reply["stop_details"]["explanation"]
                .as_str()
                .or(reply["stop_details"]["category"].as_str()),
        )),
        "max_tokens" | "model_context_window_exceeded" => Some(CUT_OFF.into()),
        _ => None,
    };
    Turn {
        text: joined(
            said.iter()
                .filter(|block| block["type"] == "text")
                .filter_map(|block| block["text"].as_str()),
        ),
        calls,
        failed,
        model: text(&reply["model"]),
        usage: claude_usage(reply),
        raw: Value::Array(blocks),
    }
}

// ---- OpenAI, OpenRouter -----------------------------------------------------------------------------

/// A request of the Responses API. `thinks`: the model's reasoning is asked for encrypted, to be sent back (OpenAI,
/// where nothing is stored; OpenRouter stores nothing either and takes neither field).
fn responses_talk(model: &str, talk: &Talk, router: bool, thinks: bool) -> Value {
    let tools: Vec<Value> = talk
        .tools
        .iter()
        .map(|t| {
            json!({"type": "function", "name": t.name, "description": t.description,
                   "parameters": t.schema, "strict": false})
        })
        .collect();
    let mut input: Vec<Value> = Vec::new();
    for said in talk.said {
        match said {
            Said::User(text) => input
                .push(json!({"role": "user", "content": [{"type": "input_text", "text": text}]})),
            Said::Model(raw) => input.extend(raw.as_array().into_iter().flatten().cloned()),
            Said::Results(outcomes) => {
                for outcome in outcomes {
                    let output = match outcome.failed {
                        true => format!("Failed: {}", told(outcome)),
                        false => told(outcome).to_string(),
                    };
                    input.push(json!({"type": "function_call_output", "call_id": outcome.id, "output": output}));
                }
                // A result is text here; its pictures follow all of the step's results as the user's.
                let pictures: Vec<Value> = outcomes
                    .iter()
                    .flat_map(|outcome| &outcome.pictures)
                    .map(|picture| {
                        json!({"type": "input_image", "image_url": format!("data:image/jpeg;base64,{picture}")})
                    })
                    .collect();
                if !pictures.is_empty() {
                    let mut content = vec![json!({"type": "input_text", "text": PICTURES})];
                    content.extend(pictures);
                    input.push(json!({"role": "user", "content": content}));
                }
            }
        }
    }
    let mut body = json!({
        "model": model,
        "instructions": talk.system,
        "input": input,
        "tools": tools,
        "max_output_tokens": MAX_OUTPUT,
    });
    if router {
        // Only makers whose models take tools.
        body["provider"] = json!({"require_parameters": true});
    } else {
        body["store"] = json!(false);
        if thinks {
            body["include"] = json!(["reasoning.encrypted_content"]);
        }
    }
    body
}

fn responses_turn(reply: &Value) -> Turn {
    let items = reply["output"].as_array().cloned().unwrap_or_default();
    let parts = || {
        items
            .iter()
            .filter(|item| item["type"] == "message")
            .filter_map(|item| item["content"].as_array())
            .flatten()
    };
    let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
    let calls = items
        .iter()
        .filter(|item| item["type"] == "function_call")
        .map(|item| Call {
            id: text(&item["call_id"]),
            name: text(&item["name"]),
            // The arguments come as JSON in a string; what isn't JSON is left for the tool to refuse.
            arguments: item["arguments"]
                .as_str()
                .and_then(|json| serde_json::from_str(json).ok())
                .unwrap_or_else(|| item["arguments"].clone()),
        })
        .collect();
    let failed = if let Some(why) = parts().find_map(|part| part["refusal"].as_str()) {
        Some(declined(Some(why)))
    } else if reply["status"] == "incomplete" {
        Some(match reply["incomplete_details"]["reason"].as_str() {
            Some("content_filter") => declined(None),
            _ => CUT_OFF.into(),
        })
    } else {
        None
    };
    let n = |name: &str| reply["usage"][name].as_i64().unwrap_or_default();
    Turn {
        text: joined(parts().filter_map(|part| part["text"].as_str())),
        calls,
        failed,
        model: text(&reply["model"]),
        usage: Usage {
            input: n("input_tokens"),
            output: n("output_tokens"),
        },
        raw: Value::Array(items),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::path;
    use wiremock::{Mock, MockServer, Request, ResponseTemplate};

    fn tools() -> Vec<Tool> {
        vec![Tool {
            name: "list_sessions".into(),
            description: "Sessions, newest first.".into(),
            schema: json!({"type": "object", "properties": {"limit": {"type": "integer"}}}),
        }]
    }

    /// A question, a reply that asked for two tools, and what they answered: one with a picture, one failed.
    fn said(reply: Value) -> Vec<Said> {
        let outcome = |id: &str, text: &str, pictures: &[&str], failed| Outcome {
            id: id.into(),
            text: text.into(),
            pictures: pictures.iter().map(|p| p.to_string()).collect(),
            failed,
        };
        vec![
            Said::User("Which sessions are there?".into()),
            Said::Model(reply),
            Said::Results(vec![
                outcome("call-1", r#"{"sessions":[]}"#, &["AQID"], false),
                outcome("call-2", "no such session", &[], true),
            ]),
        ]
    }

    async fn serve(at: &str, reply: Value) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(path(at))
            .respond_with(ResponseTemplate::new(200).set_body_json(reply))
            .mount(&server)
            .await;
        server
    }

    async fn converse(
        service: LlmService,
        model: &str,
        server: &MockServer,
        said: &[Said],
    ) -> Turn {
        let tools = tools();
        let talk = Talk {
            system: "You are the assistant.",
            tools: &tools,
            said,
        };
        LlmClient::new(service, model, "test-key", &server.uri())
            .unwrap()
            .converse(&talk, &CancellationToken::new())
            .await
            .unwrap()
    }

    async fn sent(server: &MockServer) -> Vec<(Request, Value)> {
        let requests = server.received_requests().await.unwrap();
        requests
            .into_iter()
            .map(|request| {
                let body = request.body_json().unwrap();
                (request, body)
            })
            .collect()
    }

    #[tokio::test]
    async fn claude_is_asked_with_tools_and_gets_its_replies_back_as_they_came() {
        let before = json!([
            {"type": "thinking", "thinking": "", "signature": "signed"},
            {"type": "tool_use", "id": "call-1", "name": "list_sessions", "input": {}},
            {"type": "tool_use", "id": "call-2", "name": "get_session", "input": {"session": "x"}},
        ]);
        let reply = json!({
            "type": "message", "role": "assistant", "model": "claude-test", "stop_reason": "tool_use",
            "content": [
                {"type": "thinking", "thinking": "", "signature": "signed too"},
                {"type": "text", "text": "Let me look."},
                {"type": "tool_use", "id": "call-3", "name": "list_sessions", "input": {"limit": 5}},
            ],
            "usage": {"input_tokens": 40, "cache_read_input_tokens": 900, "cache_creation_input_tokens": 60,
                      "output_tokens": 30},
        });
        let server = serve("/v1/messages", reply.clone()).await;
        let turn = converse(
            LlmService::Claude,
            "claude-haiku-5-5",
            &server,
            &said(before.clone()),
        )
        .await;
        assert_eq!(turn.text, "Let me look.");
        assert_eq!(
            turn.calls,
            vec![Call {
                id: "call-3".into(),
                name: "list_sessions".into(),
                arguments: json!({"limit": 5})
            }]
        );
        assert_eq!(turn.failed, None);
        assert_eq!(turn.raw, reply["content"]);
        // What was read from the cache is read all the same.
        assert_eq!(
            turn.usage,
            Usage {
                input: 1000,
                output: 30
            }
        );

        let (request, body) = sent(&server).await.remove(0);
        assert_eq!(request.headers["x-api-key"], "test-key");
        assert!(request.headers.get("anthropic-beta").is_none());
        assert_eq!(body["system"], "You are the assistant.");
        assert_eq!(body["cache_control"], json!({"type": "ephemeral"}));
        assert_eq!(
            body["tools"],
            json!([{"name": "list_sessions", "description": "Sessions, newest first.",
                    "input_schema": {"type": "object", "properties": {"limit": {"type": "integer"}}}}])
        );
        assert!(body.get("fallbacks").is_none(), "this model takes none");
        assert_eq!(
            body["messages"],
            json!([
                {"role": "user", "content": [{"type": "text", "text": "Which sessions are there?"}]},
                {"role": "assistant", "content": before},
                {"role": "user", "content": [
                    {"type": "tool_result", "tool_use_id": "call-1", "content": [
                        {"type": "text", "text": r#"{"sessions":[]}"#},
                        {"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": "AQID"}},
                    ]},
                    {"type": "tool_result", "tool_use_id": "call-2", "is_error": true,
                     "content": [{"type": "text", "text": "no such session"}]},
                ]},
            ])
        );

        // A model whose declined request another one answers says so in every request.
        let server = serve("/v1/messages", reply).await;
        converse(
            LlmService::Claude,
            "claude-opus-5-5",
            &server,
            &said(before),
        )
        .await;
        let (request, body) = sent(&server).await.remove(0);
        assert_eq!(request.headers["anthropic-beta"], CLAUDE_FALLBACK);
        assert_eq!(body["fallbacks"], "default");
    }

    /// A reply that a second model finished: only what came after the `fallback` block is the reply, and of what
    /// came before, the first model's thinking and calls don't go back.
    #[test]
    fn a_reply_another_model_finished() {
        let content = json!([
            {"type": "thinking", "thinking": "", "signature": "the first model's"},
            {"type": "text", "text": "I'll start."},
            {"type": "tool_use", "id": "gone", "name": "delete_session", "input": {}},
            {"type": "fallback", "from": {"model": "a"}, "to": {"model": "b"}},
            {"type": "thinking", "thinking": "", "signature": "the second model's"},
            {"type": "text", "text": "Here it is."},
            {"type": "tool_use", "id": "call-1", "name": "list_sessions", "input": {}},
        ]);
        let turn =
            claude_turn(&json!({"content": content, "stop_reason": "tool_use", "model": "b"}));
        assert_eq!(turn.text, "Here it is.");
        assert_eq!(turn.calls.len(), 1);
        assert_eq!(turn.calls[0].id, "call-1");
        let echoed = claude_echo(&turn.raw);
        let kinds: Vec<&str> = echoed
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|block| block["type"].as_str())
            .collect();
        assert_eq!(kinds, ["text", "fallback", "thinking", "text", "tool_use"]);
        assert_eq!(echoed[2]["signature"], "the second model's");
        // Without one, nothing is taken out.
        let plain =
            json!([{"type": "thinking", "thinking": ""}, {"type": "text", "text": "Hello."}]);
        assert_eq!(claude_echo(&plain), plain);
    }

    #[tokio::test]
    async fn openai_is_asked_with_tools_and_gets_its_items_back() {
        let before = json!([
            {"type": "reasoning", "id": "rs_1", "encrypted_content": "sealed", "summary": []},
            {"type": "function_call", "id": "fc_1", "call_id": "call-1", "name": "list_sessions", "arguments": "{}"},
            {"type": "function_call", "id": "fc_2", "call_id": "call-2", "name": "get_session",
             "arguments": "{\"session\":\"x\"}"},
        ]);
        let reply = json!({
            "status": "completed", "model": "gpt-test",
            "usage": {"input_tokens": 700, "output_tokens": 25},
            "output": [
                {"type": "reasoning", "id": "rs_2", "encrypted_content": "sealed too", "summary": []},
                {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "One moment."}]},
                {"type": "function_call", "id": "fc_3", "call_id": "call-3", "name": "list_sessions",
                 "arguments": "{\"limit\":5}"},
                {"type": "function_call", "id": "fc_4", "call_id": "call-4", "name": "get_status", "arguments": ""},
            ],
        });
        let server = serve("/v1/responses", reply.clone()).await;
        let turn = converse(
            LlmService::OpenAi,
            "gpt-6.2-sol",
            &server,
            &said(before.clone()),
        )
        .await;
        assert_eq!(turn.text, "One moment.");
        assert_eq!(turn.calls.len(), 2);
        assert_eq!(turn.calls[0].id, "call-3");
        assert_eq!(turn.calls[0].arguments, json!({"limit": 5}));
        assert_eq!(turn.calls[1].arguments, json!(""), "left for the caller");
        assert_eq!(turn.raw, reply["output"]);
        assert_eq!(
            turn.usage,
            Usage {
                input: 700,
                output: 25
            }
        );

        let (request, body) = sent(&server).await.remove(0);
        assert_eq!(request.headers["authorization"], "Bearer test-key");
        assert_eq!(body["instructions"], "You are the assistant.");
        assert_eq!(body["store"], false, "nothing is kept at OpenAI");
        assert_eq!(body["include"], json!(["reasoning.encrypted_content"]));
        assert!(body.get("provider").is_none());
        assert_eq!(
            body["tools"],
            json!([{"type": "function", "name": "list_sessions", "description": "Sessions, newest first.",
                    "strict": false,
                    "parameters": {"type": "object", "properties": {"limit": {"type": "integer"}}}}])
        );
        let input = body["input"].as_array().unwrap();
        assert_eq!(
            input[0],
            json!({"role": "user", "content": [{"type": "input_text", "text": "Which sessions are there?"}]})
        );
        assert_eq!(
            json!(input[1..4]),
            before,
            "as they came, the reasoning too"
        );
        assert_eq!(
            json!(input[4..]),
            json!([
                {"type": "function_call_output", "call_id": "call-1", "output": r#"{"sessions":[]}"#},
                {"type": "function_call_output", "call_id": "call-2", "output": "Failed: no such session"},
                {"role": "user", "content": [
                    {"type": "input_text", "text": PICTURES},
                    {"type": "input_image", "image_url": "data:image/jpeg;base64,AQID"},
                ]},
            ])
        );
    }

    #[tokio::test]
    async fn openrouter_takes_neither_of_openais_fields() {
        let reply = json!({"status": "completed", "model": "maker/model", "output": [
            {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "None yet."}]},
        ]});
        let server = serve("/v1/responses", reply).await;
        let said = [Said::User("Which sessions are there?".into())];
        let turn = converse(LlmService::OpenRouter, "maker/model", &server, &said).await;
        assert_eq!((turn.text.as_str(), turn.calls.len()), ("None yet.", 0));
        let (_, body) = sent(&server).await.remove(0);
        assert_eq!(body["provider"], json!({"require_parameters": true}));
        assert!(body.get("store").is_none() && body.get("include").is_none());
    }

    /// Whether an OpenAI model thinks is read off its id. A request refused as it is goes once more the other way.
    #[tokio::test]
    async fn an_openai_model_misjudged_is_asked_the_other_way() {
        assert!(
            reasons("o3") && reasons("o4-mini") && reasons("gpt-5.2") && reasons("gpt-6.2-sol")
        );
        assert!(reasons("omni-x"), "an id that says nothing");
        assert!(!reasons("gpt-4.1") && !reasons("gpt-4o") && !reasons("gpt-5-chat-latest"));

        let server = MockServer::start().await;
        Mock::given(path("/v1/responses"))
            .respond_with(|request: &Request| {
                let body: Value = request.body_json().unwrap();
                match body.get("include") {
                    Some(_) => ResponseTemplate::new(400).set_body_json(json!({"error": {
                        "message": "Encrypted content is not supported with this model.",
                        "type": "invalid_request_error"}})),
                    None => ResponseTemplate::new(200).set_body_json(json!({"status": "completed", "output": [
                        {"type": "message", "content": [{"type": "output_text", "text": "Hello."}]}]})),
                }
            })
            .mount(&server)
            .await;
        let said = [Said::User("Hello".into())];
        let turn = converse(LlmService::OpenAi, "gpt-7-plain", &server, &said).await;
        assert_eq!(turn.text, "Hello.");
        assert_eq!(sent(&server).await.len(), 2);

        // Refused both ways: the first refusal is the one told.
        let server = MockServer::start().await;
        Mock::given(path("/v1/responses"))
            .respond_with(|request: &Request| {
                let body: Value = request.body_json().unwrap();
                let message = match body.get("include") {
                    Some(_) => "the conversation is too long",
                    None => "something else",
                };
                ResponseTemplate::new(400).set_body_json(json!({"error": {"message": message}}))
            })
            .mount(&server)
            .await;
        let tools = tools();
        let talk = Talk {
            system: "",
            tools: &tools,
            said: &said,
        };
        let refused = LlmClient::new(LlmService::OpenAi, "gpt-6.2-sol", "test-key", &server.uri())
            .unwrap()
            .converse(&talk, &CancellationToken::new())
            .await
            .unwrap_err();
        assert!(refused.to_string().contains("too long"), "{refused}");
    }

    #[test]
    fn replies_that_cant_be_used() {
        let declined = claude_turn(&json!({"stop_reason": "refusal", "content": [],
            "stop_details": {"type": "refusal", "category": "cyber", "explanation": "not this"}}));
        assert_eq!(
            declined.failed.as_deref(),
            Some("declined to answer: not this")
        );
        let cut = claude_turn(
            &json!({"stop_reason": "max_tokens", "content": [{"type": "text", "text": "And th"}]}),
        );
        assert_eq!(cut.failed.as_deref(), Some(CUT_OFF));

        let declined = responses_turn(&json!({"status": "completed", "output": [
            {"type": "message", "content": [{"type": "refusal", "refusal": "I can't help with that."}]}]}));
        assert_eq!(
            declined.failed.as_deref(),
            Some("declined to answer: I can't help with that.")
        );
        let cut = responses_turn(&json!({"status": "incomplete",
            "incomplete_details": {"reason": "max_output_tokens"}, "output": []}));
        assert_eq!(cut.failed.as_deref(), Some(CUT_OFF));
    }
}
