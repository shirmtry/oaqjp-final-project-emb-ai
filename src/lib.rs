//! Watson NLP emotion scores and the web application's HTTP interface.
use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Number};
use std::time::Duration;

pub const DEFAULT_URL:&str="https://sn-watson-emotion.labs.skills.network/v1/watson.runtime.nlp.v1/NlpService/EmotionPredict";
const MODEL: &str = "emotion_aggregated-workflow_lang_en_stock";

#[derive(Clone)]
pub struct Detector {
    url: String,
    client: reqwest::Client,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Scores {
    pub anger: Number,
    pub disgust: Number,
    pub fear: Number,
    pub joy: Number,
    pub sadness: Number,
}
impl Scores {
    pub fn dominant(&self) -> &'static str {
        // Strict comparison preserves the first entry when scores tie.
        let mut best = ("anger", &self.anger);
        for entry in [
            ("disgust", &self.disgust),
            ("fear", &self.fear),
            ("joy", &self.joy),
            ("sadness", &self.sadness),
        ] {
            if entry.1.as_f64() > best.1.as_f64() {
                best = entry
            }
        }
        best.0
    }
    fn html(&self) -> String {
        format!("For the given statement, the system response is 'anger': {}, 'disgust': {}, 'fear': {}, 'joy': {} and 'sadness': {}. The dominant emotion is <b>{}</b>.",self.anger,self.disgust,self.fear,self.joy,self.sadness,self.dominant())
    }
}

#[derive(Deserialize)]
struct Prediction {
    emotion: Scores,
}
#[derive(Deserialize)]
struct Output {
    #[serde(rename = "emotionPredictions")]
    predictions: Vec<Prediction>,
}
impl Detector {
    pub fn new(url: String) -> Result<Self, reqwest::Error> {
        Ok(Self {
            url,
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()?,
        })
    }
    pub fn from_env() -> Result<Self, reqwest::Error> {
        Self::new(std::env::var("WATSON_EMOTION_URL").unwrap_or_else(|_| DEFAULT_URL.to_owned()))
    }
    pub async fn analyze(&self, text: &str) -> Result<Option<Scores>, String> {
        if text.trim().is_empty() {
            return Ok(None);
        }
        let response = self
            .client
            .post(&self.url)
            .header("grpc-metadata-mm-model-id", MODEL)
            .json(&json!({"raw_document":{"text":text}}))
            .send()
            .await
            .map_err(|_| "Watson did not respond")?;
        if response.status() == StatusCode::BAD_REQUEST {
            return Ok(None);
        }
        let data: Output = response
            .error_for_status()
            .map_err(|_| "Watson request failed")?
            .json()
            .await
            .map_err(|_| "Invalid Watson response")?;
        data.predictions
            .into_iter()
            .next()
            .map(|p| Some(p.emotion))
            .ok_or_else(|| "No predictions returned".to_string())
    }
}

/// JSON shape used by the original package, including nulls for invalid text.
pub async fn emotion_detector(text: &str) -> Result<serde_json::Value, String> {
    let detector = Detector::from_env().map_err(|_| "Unable to create HTTP client")?;
    match detector.analyze(text).await? {
        Some(s) => {
            let mut data = json!(s);
            data["dominant_emotion"] = json!(s.dominant());
            Ok(data)
        }
        None => Ok(
            json!({"anger":null,"disgust":null,"fear":null,"joy":null,"sadness":null,"dominant_emotion":null}),
        ),
    }
}
#[derive(Deserialize)]
struct Input {
    #[serde(default, rename = "textToAnalyze")]
    text: String,
}
async fn detect(State(detector): State<Detector>, Query(input): Query<Input>) -> impl IntoResponse {
    let (status, body) = match detector.analyze(&input.text).await {
        Ok(Some(s)) => (StatusCode::OK, s.html()),
        Ok(None) => (StatusCode::OK, "Invalid text! Please try again!".to_owned()),
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            "The emotion service is unavailable. Please try again!".to_owned(),
        ),
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Html(body))
}
pub fn app(detector: Detector) -> Router {
    Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../templates/index.html")) }),
        )
        .route(
            "/static/mywebscript.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../static/mywebscript.js"),
                )
            }),
        )
        .route("/emotionDetector", get(detect))
        .with_state(detector)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orders_five_scores_and_breaks_ties_in_api_order() {
        for expected in ["anger", "disgust", "fear", "joy", "sadness"] {
            let mut v = json!({"anger":0,"disgust":0,"fear":0,"joy":0,"sadness":0});
            let tie: Scores = serde_json::from_value(v.clone()).unwrap();
            assert_eq!(tie.dominant(), "anger");
            v[expected] = json!(0.6);
            let s: Scores = serde_json::from_value(v).unwrap();
            assert_eq!(s.dominant(), expected);
        }
    }
}
