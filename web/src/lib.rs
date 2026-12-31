use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{HtmlButtonElement, HtmlInputElement, Response};
async fn fetch(text: String) -> Result<String, JsValue> {
    let encoded = js_sys::encode_uri_component(&text);
    let url = format!("./emotionDetector?textToAnalyze={encoded}");
    let response = JsFuture::from(web_sys::window().unwrap().fetch_with_str(&url))
        .await?
        .dyn_into::<Response>()?;
    if !response.ok() {
        return Err(JsValue::from_str("Unavailable"));
    }
    JsFuture::from(response.text()?)
        .await?
        .as_string()
        .ok_or(JsValue::NULL)
}
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let doc = web_sys::window().unwrap().document().unwrap();
    let input = doc
        .get_element_by_id("textToAnalyze")
        .unwrap()
        .dyn_into::<HtmlInputElement>()?;
    let result = doc.get_element_by_id("system_response").unwrap();
    let button = doc
        .get_element_by_id("analyze")
        .unwrap()
        .dyn_into::<HtmlButtonElement>()?;
    let handler = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        event.prevent_default();
        if button.disabled() {
            return;
        }
        button.set_disabled(true);
        let result = result.clone();
        let button = button.clone();
        let text = input.value();
        spawn_local(async move {
            match fetch(text).await {
                Ok(html) => result.set_inner_html(&html),
                Err(_) => result.set_text_content(Some(
                    "The emotion service is unavailable. Please try again!",
                )),
            }
            button.set_disabled(false);
        });
    });
    doc.get_element_by_id("analysis")
        .unwrap()
        .add_event_listener_with_callback("submit", handler.as_ref().unchecked_ref())?;
    handler.forget();
    Ok(())
}
