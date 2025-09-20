use worker::*;
use serde_json::Value;

#[event(start)]
pub fn start() {
    // Enable panic stack traces in the Wrangler console
    console_error_panic_hook::set_once();
}

#[event(fetch)]
pub async fn main(mut req: Request, _env: Env, _ctx: worker::Context) -> Result<Response> {
    log_request(&req);

    let path = req.path();

    // Serve frontend HTML
    if req.method() == Method::Get && path == "/" {
        let html = include_str!("index.html");
        return Response::from_html(html);
    }

    // Handle POST /process
    if req.method() == Method::Post && path == "/process" {
        // Parse JSON safely
        let body: Value = match req.json().await {
            Ok(b) => b,
            Err(_) => return Response::error("Invalid JSON", 400),
        };

        let text = match body["text"].as_str() {
            Some(t) => t,
            None => return Response::error("Missing 'text' field", 400),
        };

        let capitalized = text.to_uppercase();
        let url = format!("https://testing.cloudsofhoney.net/api/recvd/{}", capitalized);

        // Construct request safely
        let request = match Request::new(&url, Method::Get) {
            Ok(r) => r,
            Err(_) => return Response::error("Failed to construct request", 500),
        };

        // Fetch external API
        let mut resp = match Fetch::Request(request).send().await {
            Ok(r) => r,
            Err(_) => return Response::error("External API fetch failed", 502),
        };

        // Read response text
        let body_text = match resp.text().await {
            Ok(t) => t,
            Err(_) => return Response::error("Failed to read API response", 502),
        };

        return Response::ok(body_text);
    }

    // Default fallback
    Response::error("Not Found", 404)
}

// Optional: log requests to console (for debugging in dev)
fn log_request(req: &Request) {
    log::info!("Incoming request: {} {}", req.method(), req.path());
}
