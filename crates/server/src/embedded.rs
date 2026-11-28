//! Serves web UI assets compiled into the binary when `embed-web` is enabled
//! and `web/dist/` exists at build time.

use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use rust_embed::Embed;

use crate::web_ui::{self, WebUiSource};

#[derive(Embed)]
#[folder = "../../web/dist/"]
struct WebAssets;

pub fn has_embedded_assets() -> bool {
    WebAssets::iter().next().is_some()
}

pub async fn embedded_fallback(uri: axum::http::Uri) -> Response {
    let Some((path, file)) =
        web_ui::resolve_route(uri.path(), |path| WebAssets::get(path).is_some())
            .and_then(|path| WebAssets::get(&path).map(|file| (path, file)))
    else {
        return web_ui::not_found();
    };
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                mime_guess::from_path(&path)
                    .first_or_octet_stream()
                    .as_ref()
                    .to_owned(),
            ),
            (
                header::CACHE_CONTROL,
                web_ui::cache_control(WebUiSource::Embedded, &path).to_owned(),
            ),
        ],
        file.data,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_embedded_fallback_returns_plain_uncached_404_for_rejected_routes() {
        for path in ["/api/missing", "/assets/missing.js", "/%2e%2e/secret"] {
            let response = embedded_fallback(path.parse().expect("valid test URI")).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "route {path}");
            assert_eq!(
                response.headers().get(header::CONTENT_TYPE),
                Some(&header::HeaderValue::from_static(
                    "text/plain; charset=utf-8"
                )),
                "route {path}"
            );
            assert!(
                response.headers().get(header::CACHE_CONTROL).is_none(),
                "route {path}"
            );
        }
    }
}
