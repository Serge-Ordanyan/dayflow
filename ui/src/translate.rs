use gloo_net::http::Request;

/// Returns None when the service cannot translate.
pub async fn translate(text: &str, from: &str, to: &str) -> Option<String> {
    let query = String::from(js_sys::encode_uri_component(text));
    let url = format!("https://api.mymemory.translated.net/get?langpair={from}|{to}&q={query}");
    let json: serde_json::Value = Request::get(&url).send().await.ok()?.json().await.ok()?;
    let status = &json["responseStatus"];
    if status.as_u64() != Some(200) && status.as_str() != Some("200") { return None; }
    let out = json["responseData"]["translatedText"].as_str()?;
    // The service can return HTML entities such as &#39;
    let doc = web_sys::DomParser::new().ok()?.parse_from_string(out, web_sys::SupportedType::TextHtml).ok()?;
    doc.document_element()?.text_content().filter(|s| !s.is_empty())
}
