use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use image::{Rgb, RgbImage};
use serde_json::{json, Value};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use super::*;
use crate::db::Db;
use crate::model::GroupKind;
use crate::runner::tests::{mock_ximilar, Recorder};
use crate::runner::Runner;
use crate::settings::{ChatSettings, LlmSettings, Settings, SettingsStore};

/// A service that answers what the test wrote for it, a reply for each request in turn.
struct Script(Mutex<VecDeque<Value>>);

impl Respond for Script {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        let next = self.0.lock().unwrap().pop_front();
        ResponseTemplate::new(200)
            .set_body_json(next.unwrap_or_else(|| says("(the test wrote no more replies)")))
    }
}

/// The app with a key for `service`, which answers `replies`.
struct App {
    state: AppState,
    chats: Arc<Chats>,
    told: Arc<Mutex<Vec<ChatSummary>>>,
    llm: MockServer,
    dir: tempfile::TempDir,
}

async fn app_with(service: LlmService, ximilar: &str, replies: Vec<Value>) -> App {
    let llm = MockServer::start().await;
    let at = match service {
        LlmService::Claude => "/v1/messages",
        _ => "/v1/responses",
    };
    Mock::given(path(at))
        .respond_with(Script(Mutex::new(replies.into())))
        .mount(&llm)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let settings = Arc::new(SettingsStore::for_test(
        dir.path().join("settings.json"),
        Settings {
            api_base_url: ximilar.into(),
            llm: LlmSettings {
                service,
                claude_model: "claude-test".into(),
                api_base: llm.uri(),
                ..LlmSettings::default()
            },
            ..Settings::default()
        },
        "token",
    ));
    settings
        .set_secret(Secret::LlmKey(service), "test-key")
        .unwrap();
    let db = Db::memory().unwrap();
    let runner = Runner::new(
        None,
        Arc::new(Recorder::default()),
        db.clone(),
        settings.clone(),
        dir.path().join("data"),
    );
    let state = AppState {
        db,
        settings,
        runner,
    };
    let told = Arc::new(Mutex::new(Vec::new()));
    let heard = told.clone();
    let chats = Chats::new(state.clone(), move |chat| heard.lock().unwrap().push(chat));
    App {
        state,
        chats,
        told,
        llm,
        dir,
    }
}

async fn app(replies: Vec<Value>) -> App {
    app_with(LlmService::Claude, "http://127.0.0.1:9", replies).await
}

impl App {
    /// The user writes, in a conversation or a new one; its id.
    fn say(&self, id: Option<&str>, text: &str) -> String {
        self.chats
            .send(id, text, None, None)
            .unwrap()
            .summary
            .chat
            .id
    }

    /// What the service was asked, request by request.
    async fn asked(&self) -> Vec<Value> {
        let requests = self.llm.received_requests().await.unwrap();
        requests.iter().map(|r| r.body_json().unwrap()).collect()
    }

    fn mode(&self, mode: &str) {
        self.state
            .settings
            .remember(|settings| settings.chat.mode = mode.into())
            .unwrap();
    }

    fn collections(&self) -> Vec<String> {
        let inventory = self.state.db.inventory().unwrap();
        inventory.collections.into_iter().map(|c| c.name).collect()
    }
}

fn claude(stop: &str, content: Value) -> Value {
    json!({"type": "message", "role": "assistant", "model": "claude-test", "stop_reason": stop,
           "content": content, "usage": {"input_tokens": 100, "output_tokens": 10}})
}

fn says(text: &str) -> Value {
    claude("end_turn", json!([{"type": "text", "text": text}]))
}

/// A reply asking for tools: (the call's id, the tool, its arguments).
fn wants(calls: &[(&str, &str, Value)]) -> Value {
    let mut content = vec![
        json!({"type": "thinking", "thinking": "", "signature": "signed"}),
        json!({"type": "text", "text": "Let me look."}),
    ];
    content.extend(calls.iter().map(
        |(id, name, input)| json!({"type": "tool_use", "id": id, "name": name, "input": input}),
    ));
    claude("tool_use", Value::Array(content))
}

fn kinds(view: &ChatView) -> Vec<&'static str> {
    view.messages
        .iter()
        .map(|message| match message {
            Message::User { .. } => "user",
            Message::Model { .. } => "model",
            Message::Results { .. } => "results",
            Message::Note { .. } => "note",
        })
        .collect()
}

fn results(view: &ChatView) -> Vec<ResultView> {
    view.messages
        .iter()
        .filter_map(|message| match message {
            Message::Results { results, .. } => Some(results.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn notes(view: &ChatView) -> Vec<(String, String)> {
    view.messages
        .iter()
        .filter_map(|message| match message {
            Message::Note { code, text, .. } => Some((code.clone(), text.clone())),
            _ => None,
        })
        .collect()
}

/// A question is answered from what a tool returns: the tool runs without asking, as it only reads, and its
/// result goes back to the model behind the model's own reply, unchanged.
#[tokio::test(flavor = "multi_thread")]
async fn answers_from_what_a_tool_returns() {
    let first = wants(&[("call-1", "list_sessions", json!({"limit": 5}))]);
    let app = app(vec![first.clone(), says("You have no sessions yet.")]).await;
    let id = app.say(
        None,
        "How many sessions do I have?\nAnd which is the newest?",
    );
    app.chats.idle(&id).await;

    let view = app.chats.get(&id).unwrap();
    assert_eq!(kinds(&view), ["user", "model", "results", "model"]);
    let Message::Model { text, calls, .. } = &view.messages[1] else {
        panic!()
    };
    assert_eq!(text, "Let me look.");
    assert_eq!(
        (
            calls[0].name.as_str(),
            calls[0].title.as_str(),
            calls[0].group.as_str()
        ),
        ("list_sessions", "List sessions", "read")
    );
    assert_eq!(calls[0].arguments, json!({"limit": 5}));
    let answered = results(&view);
    assert_eq!(
        (answered[0].id.as_str(), answered[0].state),
        ("call-1", "done")
    );
    assert_eq!(
        answered[0].text, "{}",
        "compact: no sessions, nothing to list"
    );
    let Message::Model { text, calls, .. } = &view.messages[3] else {
        panic!()
    };
    assert_eq!(
        (text.as_str(), calls.len()),
        ("You have no sessions yet.", 0)
    );

    let chat = &view.summary.chat;
    assert_eq!(chat.title, "How many sessions do I have?");
    assert_eq!(
        (chat.service, chat.model.as_str()),
        (LlmService::Claude, "claude-test")
    );
    assert_eq!(
        (chat.input_tokens, chat.output_tokens, chat.questions),
        (200, 20, 1)
    );
    assert!(!view.summary.running && view.summary.asks.is_none());
    assert_eq!(app.chats.list().unwrap(), vec![view.summary.clone()]);
    // The page heard of every step, last of the end.
    let told = app.told.lock().unwrap().clone();
    assert!(told.len() >= 3 && told[0].running);
    assert_eq!(told.last(), Some(&view.summary));
    // The next conversation starts with the same service; no model was typed.
    let kept = app.state.settings.get().chat;
    assert_eq!((kept.service.as_str(), kept.model.as_str()), ("claude", ""));

    let asked = app.asked().await;
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0]["system"], INSTRUCTIONS);
    let offered: Vec<&str> = asked[0]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    // Everything an agent has, whatever Settings › AI agents allows, but what only a session's engine answers.
    for tool in [
        "list_sessions",
        "create_session",
        "search_cards",
        "delete_session",
        "ebay_publish",
    ] {
        assert!(offered.contains(&tool), "{tool}");
    }
    for tool in [
        "next_cards_to_identify",
        "identify_cards",
        "grade_cards",
        "price_cards",
        "preview_crop",
    ] {
        assert!(!offered.contains(&tool), "{tool}");
    }
    assert_eq!(offered.len(), chat_tools().len());
    // The message says when it was sent: that is how the model knows the day.
    let question = asked[0]["messages"][0]["content"][0]["text"]
        .as_str()
        .unwrap();
    let (stamp, text) = question.split_once('\n').unwrap();
    assert!(
        stamp.starts_with('[') && stamp.ends_with(']') && stamp.len() == 22,
        "{stamp}"
    );
    assert_eq!(
        text,
        "How many sessions do I have?\nAnd which is the newest?"
    );
    let messages = asked[1]["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 3);
    assert_eq!(
        messages[0], asked[0]["messages"][0],
        "the same from request to request"
    );
    assert_eq!(
        messages[1],
        json!({"role": "assistant", "content": first["content"]})
    );
    assert_eq!(
        messages[2]["content"],
        json!([{"type": "tool_result", "tool_use_id": "call-1", "content": [{"type": "text", "text": "{}"}]}])
    );
    assert_eq!(asked[1]["tools"], asked[0]["tools"]);
}

/// A change waits for the user: allowed, it is made; declined, it isn't and the model is told so.
#[tokio::test(flavor = "multi_thread")]
async fn a_change_waits_for_the_users_yes() {
    let make =
        |call: &str, name: &str| wants(&[(call, "create_collection", json!({"name": name}))]);
    let app = app(vec![
        make("call-1", "For sale"),
        says("Made it."),
        make("call-2", "Personal"),
        says("Then I leave it."),
    ])
    .await;
    let id = app.say(None, "Make a collection called For sale");
    let call = app.chats.asked(&id).await;
    assert_eq!(call, "call-1");
    let waiting = app.chats.get(&id).unwrap().summary;
    assert!(waiting.running);
    assert_eq!(waiting.asks.as_deref(), Some("call-1"));
    assert!(
        app.collections().is_empty(),
        "nothing is made before the yes"
    );
    // One answer at a time, and only to what waits.
    let busy = app
        .chats
        .send(Some(&id), "and another", None, None)
        .unwrap_err();
    assert!(busy.to_string().contains("still answering"), "{busy}");
    assert!(app.chats.decide(&id, "call-7", true).is_err());

    app.chats.decide(&id, "call-1", true).unwrap();
    app.chats.idle(&id).await;
    assert_eq!(app.collections(), ["For sale"]);
    let view = app.chats.get(&id).unwrap();
    assert_eq!(results(&view)[0].state, "done");
    assert!(
        app.chats.decide(&id, "call-1", true).is_err(),
        "nothing waits any more"
    );

    app.say(Some(&id), "And one called Personal");
    assert_eq!(app.chats.asked(&id).await, "call-2");
    app.chats.decide(&id, "call-2", false).unwrap();
    app.chats.idle(&id).await;
    assert_eq!(app.collections(), ["For sale"]);
    let view = app.chats.get(&id).unwrap();
    let declined = &results(&view)[1];
    assert_eq!(declined.state, "declined");
    assert_eq!(declined.text, DECLINED);
    assert_eq!(view.summary.chat.questions, 2);
    // The model reads that it was declined.
    let asked = app.asked().await;
    let last = asked[3]["messages"].as_array().unwrap().last().unwrap();
    assert_eq!(last["content"][0]["is_error"], true);
    assert_eq!(last["content"][0]["content"][0]["text"], DECLINED);
}

/// The other mode: "Run & review" tools run without asking, deleting still asks. Whatever the mode, looking at
/// eBay needs no yes, and marking a card sold, which ends its listing there, needs one.
#[tokio::test(flavor = "multi_thread")]
async fn run_and_review_runs_without_asking() {
    let app = app(vec![
        wants(&[("call-1", "create_collection", json!({"name": "For sale"}))]),
        wants(&[("call-2", "delete_collection", json!({"name": "For sale"}))]),
        wants(&[
            ("call-3", "ebay_status", json!({"session": "latest"})),
            ("call-4", "mark_sold", json!({"item_ids": [1]})),
        ]),
        says("Made and deleted."),
    ])
    .await;
    app.mode(ChatSettings::RUN);
    let id = app.say(None, "Make a collection, delete it, then sell my card");
    assert_eq!(app.chats.asked(&id).await, "call-2");
    assert_eq!(app.collections(), ["For sale"], "made without a question");
    app.chats.decide(&id, "call-2", true).unwrap();
    assert_eq!(app.chats.asked(&id).await, "call-4");
    assert!(app.collections().is_empty());
    app.chats.decide(&id, "call-4", false).unwrap();
    app.chats.idle(&id).await;
    let view = app.chats.get(&id).unwrap();
    assert_eq!(
        kinds(&view),
        ["user", "model", "results", "model", "results", "model", "results", "model"]
    );
    let states: Vec<&str> = results(&view).iter().map(|result| result.state).collect();
    // There is no session to look at, which the model is told as any tool's error.
    assert_eq!(states, ["done", "done", "failed", "declined"]);
    let Message::Model { calls, .. } = &view.messages[5] else {
        panic!()
    };
    assert_eq!(
        (calls[0].group.as_str(), calls[1].group.as_str()),
        ("read", "market")
    );
}

/// Stop while a call waits: it and the calls after it are answered as not run, so the conversation can go on.
#[tokio::test(flavor = "multi_thread")]
async fn stopping_answers_the_calls_that_never_ran() {
    let app = app(vec![
        wants(&[
            ("call-1", "create_collection", json!({"name": "A"})),
            ("call-2", "create_collection", json!({"name": "B"})),
        ]),
        says("Nothing was made."),
    ])
    .await;
    let id = app.say(None, "Make two collections");
    app.chats.asked(&id).await;
    app.chats.stop(&id);
    app.chats.idle(&id).await;
    assert!(app.collections().is_empty());
    let view = app.chats.get(&id).unwrap();
    assert_eq!(kinds(&view), ["user", "model", "results", "note"]);
    let unrun = results(&view);
    assert_eq!(unrun.len(), 2);
    assert!(unrun
        .iter()
        .all(|result| result.state == "stopped" && result.text == STOPPED));
    assert_eq!(notes(&view), [("stopped".to_string(), String::new())]);
    assert!(!view.summary.running);

    app.say(Some(&id), "What happened?");
    app.chats.idle(&id).await;
    let asked = app.asked().await;
    let messages = asked[1]["messages"].as_array().unwrap();
    let ids: Vec<&Value> = messages[2]["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|result| &result["tool_use_id"])
        .collect();
    assert_eq!(ids, ["call-1", "call-2"]);
    assert!(messages[3]["content"][0]["text"]
        .as_str()
        .unwrap()
        .ends_with("What happened?"));
}

/// The app quit while a tool waited for the user: the reply's call has no result. It gets one before the
/// conversation goes on. And a conversation keeps the instructions and tools it began with.
#[tokio::test(flavor = "multi_thread")]
async fn an_answer_cut_short_is_closed_before_the_next_message() {
    let app = app(vec![says("What would you like instead?")]).await;
    let setup = json!({"system": "As it was then.", "tools": []});
    let chat = app
        .state
        .db
        .create_chat("Make it", LlmService::Claude, "claude-then", &setup)
        .unwrap();
    let call = json!({"id": "call-9", "name": "create_collection", "arguments": {"name": "X"}});
    let raw = json!([{"type": "tool_use", "id": "call-9", "name": "create_collection", "input": {"name": "X"}}]);
    for (kind, body) in [
        (
            "user",
            json!({"text": "Make it", "at": "2026-12-20T10:00:00+01:00"}),
        ),
        ("model", json!({"raw": raw, "text": "", "calls": [call]})),
    ] {
        app.state
            .db
            .add_chat_message(&chat.id, kind, &body)
            .unwrap();
    }
    app.say(Some(&chat.id), "Never mind");
    app.chats.idle(&chat.id).await;
    let view = app.chats.get(&chat.id).unwrap();
    assert_eq!(kinds(&view), ["user", "model", "results", "user", "model"]);
    assert_eq!(results(&view)[0].text, STOPPED);

    let asked = app.asked().await.remove(0);
    assert_eq!(asked["model"], "claude-then");
    assert_eq!(asked["system"], "As it was then.");
    assert_eq!(asked["tools"], json!([]));
    let messages = asked["messages"].as_array().unwrap();
    assert_eq!(
        messages[0]["content"][0]["text"],
        "[Sun 2026-12-20 10:00]\nMake it"
    );
    assert_eq!(messages[1]["content"], raw);
    assert_eq!(messages[2]["content"][0]["tool_use_id"], "call-9");
    assert_eq!(messages[2]["content"][0]["is_error"], true);
}

/// Without a key nothing is kept. A reply that can't be used isn't kept either: a note says why.
#[tokio::test(flavor = "multi_thread")]
async fn what_cant_be_answered() {
    let declined = json!({"type": "message", "model": "claude-test", "stop_reason": "refusal", "content": [],
        "stop_details": {"type": "refusal", "explanation": "not this"},
        "usage": {"input_tokens": 50, "output_tokens": 0}});
    let nothing = claude(
        "end_turn",
        json!([{"type": "thinking", "thinking": "", "signature": "s"}]),
    );
    let unknown = wants(&[("call-1", "identify_cards", json!({}))]);
    let app = app(vec![
        declined,
        nothing,
        unknown,
        says("I can't do that here."),
    ])
    .await;

    let no_key = app
        .chats
        .send(None, "Hello", Some(LlmService::OpenAi), None)
        .unwrap_err();
    assert!(no_key.to_string().contains("no OpenAI API key"), "{no_key}");
    assert!(app.chats.send(None, "  ", None, None).is_err());
    assert!(app.chats.list().unwrap().is_empty());

    let id = app.say(None, "Hello");
    app.chats.idle(&id).await;
    let view = app.chats.get(&id).unwrap();
    assert_eq!(kinds(&view), ["user", "note"]);
    assert_eq!(
        notes(&view)[0],
        (
            "error".to_string(),
            "declined to answer: not this".to_string()
        )
    );
    assert_eq!(view.summary.chat.input_tokens, 50, "billed all the same");

    app.say(Some(&id), "Hello?");
    app.chats.idle(&id).await;
    let view = app.chats.get(&id).unwrap();
    assert_eq!(kinds(&view), ["user", "note", "user", "note"]);
    assert_eq!(notes(&view)[1].0, "empty");

    // A tool there isn't for the assistant (a session's agent has it) is answered, not run.
    app.say(Some(&id), "Identify my cards yourself");
    app.chats.idle(&id).await;
    let view = app.chats.get(&id).unwrap();
    let refused = results(&view).remove(0);
    assert_eq!(refused.state, "failed");
    assert_eq!(refused.text, "no tool named identify_cards");

    app.chats.delete(&id).unwrap();
    assert!(app.chats.list().unwrap().is_empty());
    assert!(app.chats.get(&id).is_err());
}

/// A model that asks for tools without end is stopped, and says so.
#[tokio::test(flavor = "multi_thread")]
async fn a_model_going_in_circles_is_stopped() {
    let again = wants(&[("call-1", "get_inventory", json!({}))]);
    let app = app(vec![again; MAX_STEPS + 5]).await;
    let id = app.say(None, "What is in my boxes?");
    app.chats.idle(&id).await;
    assert_eq!(app.asked().await.len(), MAX_STEPS);
    let view = app.chats.get(&id).unwrap();
    assert_eq!(notes(&view), [("steps".to_string(), String::new())]);
    assert_eq!(view.summary.chat.input_tokens, 100 * MAX_STEPS as i64);
}

/// OpenAI's format, through the loop: the model's items go back as they came, a call without arguments runs, and
/// the model typed for the conversation is the one asked and remembered.
#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_with_openai() {
    let items = json!([
        {"type": "reasoning", "id": "rs_1", "encrypted_content": "sealed", "summary": []},
        {"type": "function_call", "id": "fc_1", "call_id": "call-1", "name": "get_inventory", "arguments": ""},
    ]);
    let usage = json!({"input_tokens": 300, "output_tokens": 40});
    let app = app_with(
        LlmService::OpenAi,
        "http://127.0.0.1:9",
        vec![
            json!({"status": "completed", "model": "gpt-test", "usage": usage, "output": items}),
            json!({"status": "completed", "model": "gpt-test", "usage": usage, "output": [
                {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "No boxes yet."}]},
            ]}),
        ],
    )
    .await;
    app.state
        .db
        .create_group(GroupKind::Location, "Box 1", "")
        .unwrap();
    let sent = app
        .chats
        .send(
            None,
            "What is in my boxes?",
            Some(LlmService::OpenAi),
            Some(" gpt-9-mini "),
        )
        .unwrap();
    let id = sent.summary.chat.id;
    app.chats.idle(&id).await;
    let view = app.chats.get(&id).unwrap();
    assert_eq!(kinds(&view), ["user", "model", "results", "model"]);
    assert!(results(&view)[0].text.contains("Box 1"));
    assert_eq!(view.summary.chat.model, "gpt-9-mini");
    assert_eq!(
        (
            view.summary.chat.input_tokens,
            view.summary.chat.output_tokens
        ),
        (600, 80)
    );
    let kept = app.state.settings.get().chat;
    assert_eq!(
        (kept.service.as_str(), kept.model.as_str()),
        ("openai", "gpt-9-mini")
    );

    let asked = app.asked().await;
    assert_eq!(asked[1]["model"], "gpt-9-mini");
    assert_eq!(asked[1]["instructions"], INSTRUCTIONS);
    let input = asked[1]["input"].as_array().unwrap();
    assert_eq!(input.len(), 4);
    assert_eq!(json!(input[1..3]), items);
    assert_eq!(input[3]["type"], "function_call_output");
    assert_eq!(input[3]["call_id"], "call-1");
    assert!(input[3]["output"].as_str().unwrap().contains("Box 1"));
}

/// "Can you analyse the folder …": the assistant makes the session and waits for it, against a mock Ximilar.
#[tokio::test(flavor = "multi_thread")]
async fn the_assistant_analyses_a_folder() {
    let ximilar = mock_ximilar().await;
    let dir = tempfile::tempdir().unwrap();
    let cards = dir.path().join("pokemon-en");
    std::fs::create_dir_all(&cards).unwrap();
    for name in ["a", "b"] {
        RgbImage::from_pixel(630, 880, Rgb([200, 30, 30]))
            .save(cards.join(format!("{name}.png")))
            .unwrap();
    }
    let folder = cards.to_string_lossy().into_owned();
    let app = app_with(
        LlmService::Claude,
        &ximilar.uri(),
        vec![
            wants(&[("call-1", "inspect_folder", json!({"path": folder}))]),
            wants(&[(
                "call-2",
                "create_session",
                json!({"path": folder, "card_type": "tcg"}),
            )]),
            wants(&[(
                "call-3",
                "wait_for_session",
                json!({"session": "latest", "timeout_seconds": 60}),
            )]),
            says("Two cards, both identified."),
        ],
    )
    .await;
    app.mode(ChatSettings::RUN);
    let id = app.say(None, &format!("Can you analyse the folder {folder}?"));
    app.chats.idle(&id).await;
    let view = app.chats.get(&id).unwrap();
    assert_eq!(notes(&view), []);
    let answered = results(&view);
    assert!(
        answered.iter().all(|result| result.state == "done"),
        "{answered:?}"
    );
    let inspected: Value = serde_json::from_str(&answered[0].text).unwrap();
    assert_eq!(inspected["images"], 2);
    let run: Value = serde_json::from_str(&answered[2].text).unwrap();
    assert_eq!(run["finished"], true, "{run}");
    assert_eq!(run["counts"]["identified"], 2);
    let sessions = app.state.db.sessions().unwrap();
    assert_eq!(sessions.len(), 1);
    assert!(app.dir.path().join("data").exists());
}

#[test]
fn a_conversation_is_called_by_how_it_began() {
    assert_eq!(
        title_of("\n  How many cards?  \nAnd where?"),
        "How many cards?"
    );
    let long = "what is the price of the last few sessions and of every card in them, by box";
    let title = title_of(long);
    assert_eq!(title.chars().count(), TITLE_MAX);
    assert!(title.ends_with('…') && long.starts_with(title.trim_end_matches('…')));
    assert_eq!(cut("čaj".into(), 2, "…"), "č…", "never inside a letter");
    assert_eq!(cut("tea".into(), 3, "…"), "tea");
}
