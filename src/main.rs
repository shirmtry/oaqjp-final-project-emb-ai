use emotion_detector::{app, Detector};
use std::io::{self, Read};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("--json") {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        println!("{}", emotion_detector::emotion_detector(&input).await?);
        return Ok(());
    }
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "5000".to_string())
        .parse()?;
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let listener = tokio::net::TcpListener::bind((host, port)).await?;
    eprintln!("Emotion detector listening on {}", listener.local_addr()?);
    axum::serve(listener, app(Detector::from_env()?))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
