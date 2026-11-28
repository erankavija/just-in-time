//! Routing and caching shared by the embedded and the directory web UI.

use axum::extract::Request;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use percent_encoding::percent_decode_str;
use std::path::Path;
use std::sync::Arc;
use tower_http::services::ServeFile;

/// The single-page application's entry point, relative to the web UI root.
pub const ENTRY_PAGE: &str = "index.html";

/// Where a web UI's files come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebUiSource {
    /// Compiled into the binary, fixed for the life of the process.
    Embedded,
    /// Read from a directory that can be rebuilt while the server runs.
    Directory,
}

fn decoded_route(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    if bytes.iter().enumerate().any(|(index, byte)| {
        *byte == b'%'
            && (!bytes.get(index + 1).is_some_and(u8::is_ascii_hexdigit)
                || !bytes.get(index + 2).is_some_and(u8::is_ascii_hexdigit))
    }) {
        return None;
    }
    percent_decode_str(path)
        .decode_utf8()
        .ok()
        .map(|decoded| decoded.into_owned())
}

fn is_forbidden_route(path: &str) -> bool {
    path == "api"
        || path.starts_with("api/")
        || path.starts_with('/')
        || path.contains('\\')
        || path.bytes().any(|byte| byte.is_ascii_control())
        || path.split('/').any(|segment| matches!(segment, "." | ".."))
}

/// Resolves a request path to the web UI file it serves: the existing file it
/// names, or [`ENTRY_PAGE`] for an extensionless client route.
///
/// `None` means `404`: an API route, a traversal-shaped or malformed path, or
/// a missing file-like asset.
pub fn resolve_route(request_path: &str, exists: impl Fn(&str) -> bool) -> Option<String> {
    let decoded = decoded_route(request_path.trim_start_matches('/'))?;
    if is_forbidden_route(&decoded) {
        None
    } else if !decoded.is_empty() && exists(&decoded) {
        Some(decoded)
    } else {
        Path::new(&decoded)
            .extension()
            .is_none()
            .then(|| ENTRY_PAGE.to_owned())
    }
}

/// The `Cache-Control` value for a web UI file.
///
/// The entry page names the current build, so every load revalidates it.
/// Other embedded files are immutable because they are fixed for the life of
/// the binary; a directory can be rebuilt under unchanged file names while the
/// server runs, so its files revalidate too.
pub fn cache_control(source: WebUiSource, path: &str) -> &'static str {
    match source {
        _ if path == ENTRY_PAGE => "no-cache",
        WebUiSource::Embedded => "public, max-age=31536000, immutable",
        WebUiSource::Directory => "no-cache",
    }
}

/// The Content-Security-Policy of the entry page `page`: scripts only from
/// this origin, plus each inline script the page itself holds (its import
/// map), allowed by its SHA-256, so no injected inline script runs.
pub fn entry_page_policy(page: &[u8]) -> String {
    use sha2::Digest;
    let text = String::from_utf8_lossy(page);
    let hashes: String = text
        .split("<script")
        .skip(1)
        .filter_map(|tag| {
            let (attributes, rest) = tag.split_once('>')?;
            let (body, _) = rest.split_once("</script>")?;
            (!attributes.contains("src=")).then(|| {
                let digest = sha2::Sha256::digest(body.as_bytes());
                format!(" 'sha256-{}'", data_encoding::BASE64.encode(&digest))
            })
        })
        .collect();
    format!(
        "default-src 'self'; script-src 'self'{hashes}; style-src 'self' 'unsafe-inline'; \
         img-src 'self' data: https:; font-src 'self' data:; connect-src 'self'; frame-src 'self'; \
         object-src 'none'; base-uri 'self'; form-action 'self'"
    )
}

pub(crate) fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "not found").into_response()
}

/// Serves the web UI from `root` with [`resolve_route`] and
/// [`cache_control`]; conditional requests revalidate against `Last-Modified`.
pub async fn serve_directory(root: Arc<Path>, request: Request) -> Response {
    let Some(path) = resolve_route(request.uri().path(), |path| root.join(path).is_file()) else {
        return not_found();
    };
    match ServeFile::new(root.join(&path)).try_call(request).await {
        Ok(mut response) => {
            if response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED {
                response.headers_mut().insert(
                    header::CACHE_CONTROL,
                    HeaderValue::from_static(cache_control(WebUiSource::Directory, &path)),
                );
                if path == ENTRY_PAGE {
                    let policy =
                        entry_page_policy(&std::fs::read(root.join(&path)).unwrap_or_default());
                    if let Ok(value) = HeaderValue::from_str(&policy) {
                        response
                            .headers_mut()
                            .insert(header::CONTENT_SECURITY_POLICY, value);
                    }
                }
            }
            response.into_response()
        }
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use std::time::{Duration, SystemTime};

    fn is_revalidated_on_every_load(cache_control: &str) -> bool {
        cache_control
            .split(',')
            .map(str::trim)
            .any(|directive| matches!(directive, "no-cache" | "no-store"))
    }

    fn web_dir() -> (tempfile::TempDir, Arc<Path>) {
        let dir = tempfile::tempdir().expect("temp web dir");
        std::fs::write(dir.path().join(ENTRY_PAGE), "<html>entry</html>").unwrap();
        std::fs::create_dir(dir.path().join("assets")).unwrap();
        std::fs::write(dir.path().join("assets/app.js"), "build 1").unwrap();
        let root: Arc<Path> = dir.path().into();
        (dir, root)
    }

    async fn get(root: &Arc<Path>, path: &str, if_modified_since: Option<&str>) -> Response {
        let request = if_modified_since
            .into_iter()
            .fold(Request::get(path), |request, since| {
                request.header(header::IF_MODIFIED_SINCE, since)
            })
            .body(Body::empty())
            .unwrap();
        serve_directory(Arc::clone(root), request).await
    }

    fn header_str(response: &Response, name: header::HeaderName) -> String {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn test_resolve_route_serves_existing_files_by_their_decoded_name() {
        let exists = |path: &str| matches!(path, "index.html" | "assets/Café app.js");
        assert_eq!(
            resolve_route("/index.html", exists).as_deref(),
            Some(ENTRY_PAGE)
        );
        assert_eq!(
            resolve_route("/assets/Caf%C3%A9%20app.js", exists).as_deref(),
            Some("assets/Café app.js")
        );
    }

    #[test]
    fn test_resolve_route_returns_entry_page_for_root_and_client_routes() {
        for path in ["/", "", "/issues/abc123", "/projects/current/board"] {
            assert_eq!(
                resolve_route(path, |_| false).as_deref(),
                Some(ENTRY_PAGE),
                "route {path:?}"
            );
        }
    }

    #[test]
    fn test_resolve_route_rejects_api_and_missing_asset_routes() {
        for path in ["/api", "/api/missing", "/assets/missing.js", "/missing.css"] {
            assert_eq!(resolve_route(path, |_| false), None, "accepted {path:?}");
        }
    }

    #[test]
    fn test_resolve_route_rejects_traversal_shaped_routes_even_when_present() {
        for path in [
            "../secret",
            "docs/../../secret",
            "%2e%2e/secret",
            "%2E%2E%2fsecret",
            "docs/%2e%2e%5csecret",
        ] {
            assert_eq!(resolve_route(path, |_| true), None, "accepted {path:?}");
        }
    }

    #[test]
    fn test_resolve_route_rejects_invalid_percent_encoded_paths() {
        for path in [
            "docs/%", "docs/%2", "docs/%GG", "docs/%FF", "docs/%00", "%2Fetc",
        ] {
            assert_eq!(resolve_route(path, |_| false), None, "accepted {path:?}");
        }
    }

    #[test]
    fn test_cache_control_keeps_embedded_entry_page_revalidated_and_assets_immutable() {
        assert!(is_revalidated_on_every_load(cache_control(
            WebUiSource::Embedded,
            ENTRY_PAGE
        )));
        let asset = cache_control(WebUiSource::Embedded, "assets/app.css");
        assert!(asset
            .split(',')
            .any(|directive| directive.trim() == "immutable"));
    }

    #[tokio::test]
    async fn test_serve_directory_revalidates_the_entry_page_at_root_and_by_name() {
        let (_dir, root) = web_dir();
        for path in ["/", "/index.html"] {
            let response = get(&root, path, None).await;
            assert_eq!(response.status(), StatusCode::OK, "route {path}");
            assert!(
                is_revalidated_on_every_load(&header_str(&response, header::CACHE_CONTROL)),
                "route {path}"
            );
        }
    }

    #[test]
    fn test_entry_page_policy_allows_scripts_from_this_origin_and_the_pages_own_inline_scripts_by_hash(
    ) {
        let page = br#"<script type="importmap">{ "imports": {} }</script><script type="module" src="app.js"></script>"#;

        let policy = entry_page_policy(page);

        let scripts = policy
            .split(';')
            .map(str::trim)
            .find(|directive| directive.starts_with("script-src"))
            .unwrap();
        assert_eq!(
            scripts,
            "script-src 'self' 'sha256-xprw4KUsBcSs5RY8PR9SRUtJBPVyjBuamAhRQGccLSI='"
        );
        assert!(policy.contains("object-src 'none'"));
    }

    #[tokio::test]
    async fn test_serve_directory_sends_the_entry_page_policy_with_the_entry_page_only() {
        let (_dir, root) = web_dir();
        let page = get(&root, "/", None).await;
        let asset = get(&root, "/assets/app.css", None).await;

        assert!(
            header_str(&page, header::CONTENT_SECURITY_POLICY).starts_with("default-src 'self'")
        );
        assert!(asset
            .headers()
            .get(header::CONTENT_SECURITY_POLICY)
            .is_none());
    }

    #[tokio::test]
    async fn test_serve_directory_delivers_a_rebuilt_asset_on_the_next_load() {
        let (dir, root) = web_dir();
        let first = get(&root, "/assets/app.js", None).await;
        assert!(is_revalidated_on_every_load(&header_str(
            &first,
            header::CACHE_CONTROL
        )));
        let cached_as_of = header_str(&first, header::LAST_MODIFIED);

        let asset = dir.path().join("assets/app.js");
        std::fs::write(&asset, "build 2").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&asset)
            .unwrap()
            .set_modified(SystemTime::now() + Duration::from_secs(60))
            .unwrap();

        let revalidated = get(&root, "/assets/app.js", Some(&cached_as_of)).await;
        assert_eq!(revalidated.status(), StatusCode::OK);
        let body = to_bytes(revalidated.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body.as_ref(), b"build 2");
    }
}
