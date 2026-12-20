use super::tasks::{self, Known};
use super::*;
use crate::crop::Quad;
use crate::local::grade;
use crate::model::{GradingMode, IdMode, TitleTemplate};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

/// An answer as the service sends it, with what it took in tokens.
pub(crate) fn reply_of(service: LlmService, answer: &Value, input: i64, output: i64) -> Value {
    let text = answer.to_string();
    let usage = json!({"input_tokens": input, "output_tokens": output});
    match service {
        LlmService::Claude => json!({
            "type": "message", "role": "assistant", "model": "claude-test", "stop_reason": "end_turn",
            "content": [{"type": "thinking", "thinking": ""}, {"type": "text", "text": text}],
            "usage": usage,
        }),
        _ => json!({
            "status": "completed", "model": "gpt-test", "usage": usage,
            "output": [
                {"type": "reasoning", "summary": []},
                {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": text}]},
            ],
        }),
    }
}

/// The question a request asks, by its schema's name (OpenAI, OpenRouter).
pub(crate) fn asked(request: &Request) -> String {
    let body: Value = request.body_json().unwrap();
    body["text"]["format"]["name"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn picture() -> Picture {
    Picture {
        label: "The card's front, 4 × 5 pixels:".into(),
        jpeg: vec![1, 2, 3],
        size: (4, 5),
    }
}

fn question(pictures: &[Picture]) -> Question<'_> {
    Question {
        prompt: "Which card is it?".into(),
        pictures,
        name: "card",
        schema: Schema::Object(vec![
            ("note", Schema::text("what you see")),
            ("name", Schema::text("")),
        ]),
    }
}

async fn serve(at: &str, answer: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(path(at))
        .respond_with(answer)
        .mount(&server)
        .await;
    server
}

fn client(service: LlmService, model: &str, server: &MockServer) -> LlmClient {
    LlmClient::new(service, model, " test-key ", &server.uri()).unwrap()
}

async fn asks(client: &LlmClient) -> Result<Reply, LlmError> {
    let pictures = [picture()];
    match client
        .ask(&question(&pictures), &CancellationToken::new())
        .await
    {
        Ok(reply) => Ok(reply),
        Err(ApiError::Llm(e)) => Err(e),
        Err(e) => panic!("{e}"),
    }
}

async fn sent(server: &MockServer) -> (Request, Value) {
    let request = server.received_requests().await.unwrap().pop().unwrap();
    let body = request.body_json().unwrap();
    (request, body)
}

#[tokio::test]
async fn asks_openai() {
    let answer = json!({"note": "holo", "name": "Pikachu"});
    let reply = reply_of(LlmService::OpenAi, &answer, 1200, 80);
    let server = serve(
        "/v1/responses",
        ResponseTemplate::new(200).set_body_json(reply),
    )
    .await;
    let got = asks(&client(LlmService::OpenAi, "gpt-6.2-sol", &server))
        .await
        .unwrap();
    assert_eq!(got.answer, Ok(answer));
    assert_eq!(got.model, "gpt-test");
    assert_eq!(
        got.usage,
        Usage {
            input: 1200,
            output: 80
        }
    );
    let (request, body) = sent(&server).await;
    assert_eq!(request.headers["authorization"], "Bearer test-key");
    assert_eq!(body["model"], "gpt-6.2-sol");
    assert_eq!(body["store"], false, "nothing is kept at OpenAI");
    assert!(body.get("provider").is_none());
    assert_eq!(
        body["input"][0]["content"],
        json!([
            {"type": "input_text", "text": "Which card is it?"},
            {"type": "input_text", "text": "The card's front, 4 × 5 pixels:"},
            {"type": "input_image", "image_url": "data:image/jpeg;base64,AQID"},
        ])
    );
    let format = &body["text"]["format"];
    assert_eq!(
        (&format["type"], &format["strict"]),
        (&json!("json_schema"), &json!(true))
    );
    assert_eq!(format["schema"]["required"], json!(["note", "name"]));
    // In the order asked for: sorted, the name would come before what was seen.
    let raw = String::from_utf8(request.body.clone()).unwrap();
    assert!(raw.find("\"note\":").unwrap() < raw.find("\"name\":{").unwrap());
}

#[tokio::test]
async fn asks_openrouter() {
    let answer = json!({"note": "", "name": "Pikachu"});
    let reply = reply_of(LlmService::OpenRouter, &answer, 10, 2);
    let server = serve(
        "/v1/responses",
        ResponseTemplate::new(200).set_body_json(reply),
    )
    .await;
    let router = client(LlmService::OpenRouter, "google/gemini-3.8-flash", &server);
    assert_eq!(asks(&router).await.unwrap().answer, Ok(answer));
    let (_, body) = sent(&server).await;
    // Only makers that answer in the JSON asked for; OpenAI's own setting isn't sent.
    assert_eq!(body["provider"], json!({"require_parameters": true}));
    assert!(body.get("store").is_none());

    // A maker's failure comes inside an answer that says 200.
    let server = serve(
        "/v1/responses",
        ResponseTemplate::new(200)
            .set_body_json(json!({"error": {"code": 400, "message": "Image is too small"}})),
    )
    .await;
    let e = asks(&client(LlmService::OpenRouter, "a/b", &server))
        .await
        .unwrap_err();
    assert_eq!((e.status, e.failure), (Some(400), Failure::Reject));
    assert_eq!(e.to_string(), "OpenRouter: Image is too small (HTTP 400)");
}

#[tokio::test]
async fn asks_claude() {
    let answer = json!({"note": "", "name": "Pikachu"});
    let mut reply = reply_of(LlmService::Claude, &answer, 5, 7);
    reply["usage"]["cache_read_input_tokens"] = json!(100);
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .and(header("x-api-key", "test-key"))
        .and(header("anthropic-version", CLAUDE_VERSION))
        .respond_with(ResponseTemplate::new(200).set_body_json(reply))
        .mount(&server)
        .await;
    let got = asks(&client(LlmService::Claude, "claude-opus-5-5", &server))
        .await
        .unwrap();
    assert_eq!(got.answer, Ok(answer));
    assert_eq!(
        got.usage,
        Usage {
            input: 105,
            output: 7
        }
    );
    let (request, body) = sent(&server).await;
    assert_eq!(request.headers["anthropic-beta"], CLAUDE_FALLBACK);
    assert_eq!(body["fallbacks"], "default");
    assert_eq!(body["output_config"]["format"]["type"], "json_schema");
    assert!(body.get("temperature").is_none() && body.get("thinking").is_none());
    let content = &body["messages"][0]["content"];
    assert_eq!(
        content[1]["source"],
        json!({"type": "base64", "media_type": "image/jpeg", "data": "AQID"})
    );
    assert_eq!(
        content[2]["text"], "Which card is it?",
        "after the pictures"
    );

    // A model without fallbacks is asked without them: it would refuse the field.
    asks(&client(LlmService::Claude, "claude-haiku-5-5", &server))
        .await
        .unwrap();
    let (request, body) = sent(&server).await;
    assert!(!request.headers.contains_key("anthropic-beta"));
    assert!(body.get("fallbacks").is_none());
}

/// An answer that can't be used says why, and still says what it took: the service bills it.
#[test]
fn replies_without_an_answer() {
    let usage = json!({"input_tokens": 9, "output_tokens": 3});
    let took = Usage {
        input: 9,
        output: 3,
    };
    let responses = |reply: Value| {
        let mut reply = reply;
        reply["usage"] = usage.clone();
        let reply = responses_reply(&reply);
        assert_eq!(reply.usage, took);
        reply.answer.unwrap_err()
    };
    assert_eq!(
        responses(
            json!({"status": "incomplete", "incomplete_details": {"reason": "max_output_tokens"}})
        ),
        CUT_OFF
    );
    assert_eq!(
        responses(
            json!({"status": "incomplete", "incomplete_details": {"reason": "content_filter"}})
        ),
        "declined to answer"
    );
    let refusal =
        json!([{"type": "message", "content": [{"type": "refusal", "refusal": "I can't."}]}]);
    assert_eq!(
        responses(json!({"status": "completed", "output": refusal})),
        "declined to answer: I can't."
    );
    assert_eq!(responses(json!({"status": "completed"})), "gave no answer");

    let claude = |stop: &str, details: Value| {
        let reply = claude_reply(&json!({
            "stop_reason": stop, "stop_details": details, "usage": usage, "content": [],
        }));
        assert_eq!(reply.usage, took);
        reply.answer.unwrap_err()
    };
    assert_eq!(claude("max_tokens", Value::Null), CUT_OFF);
    assert_eq!(
        claude("refusal", json!({"explanation": "Not this one."})),
        "declined to answer: Not this one."
    );
    assert_eq!(claude("refusal", Value::Null), "declined to answer");
    // A request declined and answered by another model is billed for both tries.
    let both = claude_reply(&json!({
        "stop_reason": "end_turn", "content": [{"type": "text", "text": "{\"a\": 1}"}],
        "usage": {"input_tokens": 9, "output_tokens": 3, "iterations": [
            {"input_tokens": 9, "output_tokens": 1}, {"input_tokens": 9, "output_tokens": 3},
        ]},
    }));
    assert_eq!(
        both.usage,
        Usage {
            input: 18,
            output: 4
        }
    );
    assert_eq!(both.answer, Ok(json!({"a": 1})));
}

#[test]
fn finds_the_json_in_an_answer() {
    assert_eq!(
        json_of("Here it is:\n```json\n{\"a\": {\"b\": 1}}\n```"),
        Ok(json!({"a": {"b": 1}}))
    );
    assert!(json_of("{not json}").unwrap_err().contains("form"));
    assert_eq!(json_of("} {"), Err("gave no answer".into()));
}

/// Which refusals stop the run (nothing passes until the user does something), which are tried again, and which
/// are about the one card.
#[test]
fn tells_failures_apart() {
    let of = |status: u16, error: Value| failure_of(status, &error, false);
    for (status, error) in [
        (401, json!({"message": "Invalid API key"})),
        (402, json!({"message": "Insufficient credits"})),
        (403, json!({"message": "Not allowed"})),
        (404, json!({"message": "model: claude-none"})),
        (429, json!({"type": "insufficient_quota"})),
        (429, json!({"code": "credit_balance_exhausted"})),
        (429, json!({"code": "project_spend_limit_exceeded"})),
        (429, json!({"code": "organization_usage_limit_exceeded"})),
        (
            400,
            json!({"message": "Your credit balance is too low to access the Anthropic API."}),
        ),
    ] {
        assert_eq!(of(status, error.clone()), Failure::Auth, "{status} {error}");
    }
    for status in [408, 429, 500, 502, 503, 529] {
        assert_eq!(of(status, Value::Null), Failure::Retry, "{status}");
    }
    assert_eq!(failure_of(402, &Value::Null, true), Failure::Retry);
    for (status, error) in [
        (400, json!({"message": "Could not process image"})),
        (413, Value::Null),
        (403, json!({"metadata": {"reasons": ["violence"]}})),
        (403, json!({"code": "content_policy_violation"})),
    ] {
        assert_eq!(
            of(status, error.clone()),
            Failure::Reject,
            "{status} {error}"
        );
    }
}

#[tokio::test]
async fn waits_as_long_as_it_is_told() {
    struct Busy(std::sync::atomic::AtomicUsize);
    impl Respond for Busy {
        fn respond(&self, _: &Request) -> ResponseTemplate {
            match self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                0 => ResponseTemplate::new(429)
                    .insert_header("retry-after", "1")
                    .set_body_json(json!({"error": {"message": "Rate limit reached"}})),
                _ => ResponseTemplate::new(200).set_body_json(reply_of(
                    LlmService::Claude,
                    &json!({"name": "Pikachu"}),
                    1,
                    1,
                )),
            }
        }
    }
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(Busy(Default::default()))
        .mount(&server)
        .await;
    let started = std::time::Instant::now();
    let reply = asks(&client(LlmService::Claude, "claude-opus-5-5", &server))
        .await
        .unwrap();
    assert!(reply.answer.is_ok());
    assert!(started.elapsed() >= Duration::from_secs(1));
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn a_refused_key_is_said_without_the_key() {
    let server = serve(
        "/v1/responses",
        ResponseTemplate::new(401)
            .set_body_json(json!({"error": {"message": "Incorrect API key provided."}})),
    )
    .await;
    let e = asks(&client(LlmService::OpenAi, "gpt-6.2-sol", &server))
        .await
        .unwrap_err();
    assert_eq!(e.failure, Failure::Auth);
    assert_eq!(
        e.to_string(),
        "OpenAI: Incorrect API key provided. (HTTP 401)"
    );
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1,
        "not again"
    );

    // Without a key nothing is sent.
    let none = LlmClient::new(LlmService::OpenAi, "gpt-6.2-sol", "", &server.uri()).unwrap();
    let pictures = [picture()];
    let e = none
        .ask(&question(&pictures), &CancellationToken::new())
        .await
        .unwrap_err();
    assert!(matches!(e, ApiError::NoLlmKey(LlmService::OpenAi)), "{e}");
    assert_eq!(e.failure(), Failure::Auth);
    assert!(none.models().await.is_err());
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn lists_the_models_that_can_read_cards() {
    let ids = |models: Vec<LlmModel>| models.into_iter().map(|m| m.id).collect::<Vec<_>>();
    let server = serve(
        "/v1/models",
        ResponseTemplate::new(200).set_body_json(json!({"data": [
            {"id": "gpt-5.5", "created": 10},
            {"id": "gpt-6.2-sol", "created": 30},
            {"id": "o4-mini", "created": 5},
            {"id": "gpt-4-turbo", "created": 4},
            {"id": "gpt-4", "created": 3},
            {"id": "omni-moderation-latest", "created": 50},
            {"id": "gpt-realtime-2", "created": 40},
            {"id": "gpt-image-2", "created": 41},
            {"id": "text-embedding-3-large", "created": 42},
        ]})),
    )
    .await;
    let found = client(LlmService::OpenAi, "", &server).models().await;
    assert_eq!(ids(found.unwrap()), ["gpt-6.2-sol", "gpt-5.5", "o4-mini"]);

    let can = |image: bool, json: bool| json!({"image_input": {"supported": image}, "structured_outputs": {"supported": json}});
    let server = serve(
        "/v1/models",
        ResponseTemplate::new(200).set_body_json(json!({"data": [
            {"id": "claude-opus-5-5", "display_name": "Claude Opus 5.5", "capabilities": can(true, true)},
            {"id": "claude-old", "display_name": "Claude Old", "capabilities": can(true, false)},
        ]})),
    )
    .await;
    let found = client(LlmService::Claude, "", &server).models().await;
    assert_eq!(
        found.unwrap(),
        [LlmModel {
            id: "claude-opus-5-5".into(),
            name: "Claude Opus 5.5".into()
        }]
    );

    let model = |id: &str, input: &[&str], takes: &[&str]| {
        json!({"id": id, "name": format!("Name of {id}"), "architecture": {"input_modalities": input},
               "supported_parameters": takes})
    };
    let list = json!({"data": [
        model("google/gemini-3.8-flash", &["text", "image"], &["structured_outputs"]),
        model("google/gemini-3.8-flash:batch", &["text", "image"], &["structured_outputs"]),
        model("a/text-only", &["text"], &["structured_outputs"]),
        model("a/no-json", &["text", "image"], &["tools"]),
    ]});
    let server = serve(
        "/v1/models",
        ResponseTemplate::new(200).set_body_json(&list),
    )
    .await;
    Mock::given(path("/v1/key"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({"error": {"code": 401, "message": "User not found."}})),
        )
        .mount(&server)
        .await;
    // Anyone may see OpenRouter's list; with a key, it is checked.
    let anyone = LlmClient::new(LlmService::OpenRouter, "", "", &server.uri()).unwrap();
    assert_eq!(
        ids(anyone.models().await.unwrap()),
        ["google/gemini-3.8-flash"]
    );
    let refused = client(LlmService::OpenRouter, "", &server).models().await;
    assert!(refused.unwrap_err().to_string().contains("User not found."));
}

fn known(mode: IdMode) -> Known<'static> {
    Known {
        mode,
        game: "",
        titles: None,
    }
}

fn fields(q: &Question) -> Vec<&'static str> {
    match &q.schema {
        Schema::Object(fields) => fields.iter().map(|(name, _)| *name).collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn asks_what_the_session_is_about() {
    let one = [picture()];
    let auto = tasks::identify(&known(IdMode::Auto), &one);
    assert!(fields(&auto).contains(&"card_type") && !fields(&auto).contains(&"listing_title"));
    let tcg = tasks::identify(&known(IdMode::Tcg), &one);
    assert!(!fields(&tcg).contains(&"card_type"));
    assert!(!tcg.prompt.contains("The user says"));
    let comic = fields(&tasks::identify(&known(IdMode::Comics), &one));
    assert!(!comic.contains(&"game") && !comic.contains(&"serial"));

    let templates = [TitleTemplate {
        pattern: "{name} Mint #{number}".into(),
        ..TitleTemplate::default()
    }];
    let titled = Known {
        game: "Pokemon",
        titles: Some(&templates),
        ..known(IdMode::Tcg)
    };
    let two = [picture(), picture()];
    let q = tasks::identify(&titled, &two);
    assert!(q.prompt.contains("it is Pokemon"));
    assert!(q.prompt.contains("its front, then its back"));
    assert!(q.prompt.contains("{name} Mint #{number}"), "{}", q.prompt);
    assert!(fields(&q).contains(&"listing_title"));
}

#[test]
fn reads_an_identification() {
    let answer = json!({
        "note": " the number and\nthe flame symbol ", "name": "Charizard ex", "card_number": "#125/197",
        "set_name": "Obsidian Flames", "set_code": "OBF", "year": "2023", "card_type": "tcg", "game": "pokemon",
        "variant": "N/A", "brand": "", "team": "", "serial": "None", "features": "",
        "slab": {"company": "PSA", "grade": "10", "certificate": "12345678"}, "certainty": "High",
        "listing_title": "Charizard ex 125/197 Obsidian Flames PSA 10",
    });
    let card = tasks::identified(&answer, &known(IdMode::Auto)).unwrap();
    assert_eq!(card.id_type, "tcg");
    assert_eq!(card.card.card_number, "125/197");
    assert_eq!(
        card.card.subcategory, "Pokemon",
        "as the taxonomy spells it"
    );
    assert_eq!(
        (card.card.series.as_str(), card.card.serial.as_str()),
        ("", "")
    );
    assert_eq!(card.card.full_name, "Charizard ex Obsidian Flames #125/197");
    assert_eq!(card.certainty, "high");
    assert_eq!(card.note, "the number and the flame symbol");
    assert_eq!(card.slab.unwrap().certificate, "12345678");
    assert_eq!(card.title, "", "no title was asked for");

    let titled = Known {
        titles: Some(&[]),
        ..known(IdMode::Auto)
    };
    let mut answer = answer;
    assert!(!tasks::identified(&answer, &titled)
        .unwrap()
        .title
        .is_empty());
    // Too long for a listing, a grade that isn't one: the card is kept without them.
    answer["listing_title"] = json!("x".repeat(81));
    answer["slab"] = json!({"company": "PSA", "grade": "shiny", "certificate": ""});
    let card = tasks::identified(&answer, &titled).unwrap();
    assert_eq!((card.title.as_str(), card.slab), ("", None));

    // A sport it named makes it a sports card; the session's own game fills in for one it didn't name.
    answer["game"] = json!("Basketball");
    let card = tasks::identified(&answer, &known(IdMode::Auto)).unwrap();
    assert_eq!(card.id_type, "sport");
    answer["game"] = json!("Other");
    let pokemon = Known {
        game: "Pokemon",
        ..known(IdMode::Tcg)
    };
    let card = tasks::identified(&answer, &pokemon).unwrap();
    assert_eq!(card.card.subcategory, "Pokemon");
    let comic = tasks::identified(&answer, &known(IdMode::Comics)).unwrap();
    assert_eq!(
        (comic.id_type.as_str(), comic.card.subcategory.as_str()),
        ("comics", "Comics")
    );

    let none = json!({"name": "unknown", "note": "The picture shows a desk."});
    assert_eq!(
        tasks::identified(&none, &known(IdMode::Tcg)),
        Err("The picture shows a desk.".into())
    );
}

#[test]
fn rates_both_sides() {
    let scale = grade::scale("tcgplayer");
    let pictures = [picture(), picture()];
    let q = tasks::grade(GradingMode::Grade, scale, &pictures);
    assert_eq!(fields(&q), ["note", "front", "back"]);
    let side = |n: f64| json!({"shown": true, "corners": n, "edges": n, "surface": n});
    let mut answer = json!({"note": "whitening", "front": side(9.0), "back": side(6.0)});
    // A rating that is missing isn't the lowest one.
    let missing = tasks::graded(&answer, GradingMode::Grade, scale, 2);
    assert!(missing.unwrap_err().contains("centering"));
    answer["front"]["centering"] = json!(9);
    let (both, note) = tasks::graded(&answer, GradingMode::Grade, scale, 2).unwrap();
    assert_eq!(note, "whitening");
    let (front, _) = tasks::graded(&answer, GradingMode::Grade, scale, 1).unwrap();
    assert!(
        both.grade.unwrap() < front.grade.unwrap(),
        "the worn back counts: {:?} {:?}",
        both.grade,
        front.grade
    );
    // An empty back is left out; an empty front is no card.
    answer["back"]["shown"] = json!(false);
    let (no_back, _) = tasks::graded(&answer, GradingMode::Grade, scale, 2).unwrap();
    assert_eq!(no_back.grade, front.grade);
    assert_eq!(no_back.raw["noBack"], "whitening");
    answer["front"]["shown"] = json!(false);
    assert_eq!(
        tasks::graded(&answer, GradingMode::Grade, scale, 2).unwrap_err(),
        "the picture shows no card: whitening"
    );

    let one = [picture()];
    let q = tasks::grade(GradingMode::Condition, scale, &one);
    assert_eq!(fields(&q), ["note", "front"]);
    assert!(q.prompt.contains(scale.labels[0].0));
    let answer = json!({"note": "", "front": {"shown": true, "condition": scale.labels[1].0.to_lowercase()}});
    let (worn, _) = tasks::graded(&answer, GradingMode::Condition, scale, 1).unwrap();
    assert_eq!(worn.condition.as_deref(), Some(scale.labels[1].0));
}

#[test]
fn reads_corners_in_the_pictures_pixels() {
    let sized = |size| Picture { size, ..picture() };
    let pictures = [sized((400, 200)), sized((100, 100))];
    let side = |points: [[f64; 2]; 4]| {
        let [a, b, c, d] = points.map(|[x, y]| json!({"x": x, "y": y}));
        json!({"shown": true, "top_left": a, "top_right": b, "bottom_right": c, "bottom_left": d})
    };
    let [a, b, c, d] = [[40.0, 20.0], [360.0, 20.0], [360.0, 180.0], [40.0, 180.0]];
    let expected = Quad::new([[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]]).unwrap();
    let answer = json!({"note": "flat", "front": side([a, b, c, d]), "back": {"shown": false}});
    let (sides, note) = tasks::corners(&answer, &pictures);
    assert_eq!(note, "flat");
    assert_eq!(sides[0], ("front", Ok(expected)));
    assert_eq!(
        sides[1],
        ("back", Err("the picture shows no card: flat".into()))
    );

    // A card lying on its side stays named by its own corners; names that would mirror it are put right.
    let one = [sized((400, 200))];
    let lying = json!({"front": side([b, c, d, a])});
    let (sides, _) = tasks::corners(&lying, &one);
    assert_ne!(sides[0].1, Ok(expected));
    assert!(sides[0].1.is_ok());
    let mirrored = json!({"front": side([b, a, d, c])});
    let (sides, _) = tasks::corners(&mirrored, &one);
    assert_eq!(sides[0].1, Ok(expected));
    let (sides, _) = tasks::corners(&json!({"front": {"shown": true}}), &one);
    assert_eq!(sides[0].1, Err("no top left corner".into()));
}
