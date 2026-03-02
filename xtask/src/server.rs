use anyhow::Result;
use std::{fs, path::Path};
use tiny_http::{Response, Server};

pub fn serve(path: &Path) -> Result<()> {
    let addr = "0.0.0.0:8080";
    let server = Server::http(addr).map_err(|e| anyhow::anyhow!("{e}"))?;
    println!("Preview available at http://localhost:8080");

    for request in server.incoming_requests() {
        let url = request.url().to_string();
        let raw = url.trim_start_matches('/');

        let filename = if raw.is_empty() {
            "index.html".to_string()
        } else if raw.contains('.') {
            raw.to_string()
        } else {
            format!("{}.html", raw)
        };

        let path = path.join(&filename);

        let response = if path.exists() {
            let content = fs::read(&path).unwrap_or_default();
            let content_type = if filename.ends_with(".css") {
                "text/css"
            } else {
                "text/html; charset=utf-8"
            };
            Response::from_data(content)
                .with_header(tiny_http::Header::from_bytes("Content-Type", content_type).unwrap())
        } else {
            Response::from_string("404 Not Found")
                .with_status_code(404)
                .with_header(tiny_http::Header::from_bytes("Content-Type", "text/plain").unwrap())
        };

        let _ = request.respond(response);
    }

    Ok(())
}
