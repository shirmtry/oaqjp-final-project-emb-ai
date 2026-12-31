# Emotion Detector

Run `cargo run --locked`, then visit `http://localhost:5000/`. Enter an English sentence and select **Run Sentiment Analysis** to see anger, disgust, fear, joy, sadness and the strongest emotion. Use `HOST=127.0.0.1` to listen on the loopback interface only. The default is `0.0.0.0` and `PORT` defaults to 5000.

The Rust server sends the supplied sentence to the Watson NLP EmotionPredict service using the original model header. Set `WATSON_EMOTION_URL` to override the Skills Network lab URL. The lab endpoint may only be reachable inside the course environment. Avoid entering sensitive text. The browser sends the text to the server in the query string and the server forwards it to the configured service.

## Interfaces

- `GET /emotionDetector?textToAnalyze=I%20am%20glad` returns an HTML fragment. Empty input or a Watson 400 gives the original invalid-text message. Unavailable or malformed upstream responses return 502.
- `cargo run --locked -- --json` reads UTF-8 text from standard input and prints a JSON object. Invalid text has six null fields.
- Rust callers can use `emotion_detector::emotion_detector` or reuse a `Detector` across requests. The original Python import and `python server.py` forward to Rust for compatibility.

## Tests and browser build

Run `cargo test --locked` for the score and HTTP tests. They use local HTTP servers, including a Watson fixture covering the five original sentences, malformed replies and encoded text. They do not require an external service or verify the model's accuracy. The original Python unit tests still exercise the configured service.

The web form is implemented in `web/src/lib.rs`. The generated `static/mywebscript.js` is embedded by the server at compile time. Rebuild it before recompiling the server after a browser change.

Rebuild the browser assets from the repository root with stable Rust. The checked-in output runs directly in a browser and includes its own WebAssembly module.

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.132 --locked
    rustc --edition=2021 build-web.rs -o build-web
    ./build-web

On Windows use `-o build-web.exe` and run `.\build-web.exe`. The generated loader contains only the WebAssembly module and the bindings provided by wasm-bindgen.

The numbered files are preserved snapshots of the original course submissions.
