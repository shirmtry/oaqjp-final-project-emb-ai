use axum::{
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use emotion_detector::{app, Detector};
use serde_json::{json, Value};
async fn mock(headers: HeaderMap, Json(payload): Json<Value>) -> Response {
    assert_eq!(
        headers["grpc-metadata-mm-model-id"],
        "emotion_aggregated-workflow_lang_en_stock"
    );
    let text = payload["raw_document"]["text"].as_str().unwrap();
    assert_eq!(payload, json!({"raw_document":{"text":text}}));
    let id = match text {
        "I am glad this happened" | "A & B? + #đ" => "joy",
        "I am really mad about this" => "anger",
        "I feel disgusted just hearing about this" => "disgust",
        "I am so sad about this" => "sadness",
        "I am really afraid that this will happen" => "fear",
        "bad text" => return StatusCode::BAD_REQUEST.into_response(),
        "offline" => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
        "empty" => return Json(json!({"emotionPredictions":[]})).into_response(),
        _ => {
            return Json(json!({"emotionPredictions":[{"emotion":{"joy":"bad data"}}]}))
                .into_response()
        }
    };
    let mut scores = json!({"anger":0,"disgust":0,"fear":0,"joy":0,"sadness":0});
    scores[id] = json!(0.95);
    Json(json!({"emotionPredictions":[{"emotion":scores}]})).into_response()
}
async fn listen(router: Router) -> String {
    let sock = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = sock.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(sock, router).await.unwrap() });
    format!("http://{addr}")
}
async fn start() -> String {
    let url = listen(Router::new().route("/predict", post(mock))).await;
    listen(app(Detector::new(format!("{url}/predict")).unwrap())).await
}
#[tokio::test]
async fn all_examples_and_encoded_query_are_sent_to_the_model() {
    let url = start().await;
    let http = reqwest::Client::new();
    for (text, label) in [
        ("I am glad this happened", "joy"),
        ("I am really mad about this", "anger"),
        ("I feel disgusted just hearing about this", "disgust"),
        ("I am so sad about this", "sadness"),
        ("I am really afraid that this will happen", "fear"),
        ("A & B? + #đ", "joy"),
    ] {
        let res = http
            .get(format!("{url}/emotionDetector"))
            .query(&[("textToAnalyze", text)])
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), 200);
        assert_eq!(res.headers()["cache-control"], "no-store");
        let body = res.text().await.unwrap();
        assert!(body.contains(&format!("'{label}': 0.95")));
        assert!(body.ends_with(&format!("<b>{label}</b>.")));
    }
}
#[tokio::test]
async fn distinguishes_invalid_input_and_upstream_errors() {
    let url = start().await;
    for query in [
        "",
        "?textToAnalyze=",
        "?textToAnalyze=%20",
        "?textToAnalyze=bad+text",
    ] {
        let r = reqwest::get(format!("{url}/emotionDetector{query}"))
            .await
            .unwrap();
        assert_eq!(r.status(), 200);
        assert_eq!(r.text().await.unwrap(), "Invalid text! Please try again!");
    }
    for input in ["offline", "empty", "malformed"] {
        let r = reqwest::get(format!("{url}/emotionDetector?textToAnalyze={input}"))
            .await
            .unwrap();
        assert_eq!(r.status(), 502);
    }
}
#[tokio::test]
async fn serves_page_and_browser_binary() {
    let url = start().await;
    assert!(reqwest::get(&url)
        .await
        .unwrap()
        .text()
        .await
        .unwrap()
        .contains("textToAnalyze"));
    let js = reqwest::get(format!("{url}/static/mywebscript.js"))
        .await
        .unwrap();
    assert!(js.headers()["content-type"]
        .to_str()
        .unwrap()
        .contains("javascript"));
    assert!(js.text().await.unwrap().contains("wasm_bindgen"));
}
