//! `esther-research`: `src/index.html`, answered at `/`.
//!
//! | Request | Answer |
//! |---|---|
//! | `GET /`, `HEAD /` | `200`, the page as `text/html; charset=utf-8` |
//! | Another method at `/` | `405`, with `Allow: GET, HEAD` |
//! | Any other path | `404` |

use bindings::exports::wasi::http::handler::Guest;
use http::header::{ALLOW, CONTENT_TYPE};
use http::{Method, StatusCode};
use wasip3::http::types::{ErrorCode, Request, Response};
use wasip3::http_compat::{http_from_wasi_request, http_into_wasi_response};

/// The page.
const PAGE: &str = include_str!("index.html");

/// The component: it exports `wasi:http/handler`.
struct App;

impl Guest for App {
    async fn handle(request: Request) -> Result<Response, ErrorCode> {
        let request = http_from_wasi_request(request)?;
        http_into_wasi_response(answer(request.method(), request.uri().path()))
    }
}

/// Returns the answer to `method` at `path`: the page at `/`, read by `GET` or `HEAD`.
fn answer(method: &Method, path: &str) -> http::Response<String> {
    let response = http::Response::builder();
    let response = match (method, path) {
        (&Method::GET | &Method::HEAD, "/") => response
            .header(CONTENT_TYPE, "text/html; charset=utf-8")
            .body(PAGE.to_owned()),
        (_, "/") => response
            .status(StatusCode::METHOD_NOT_ALLOWED)
            .header(ALLOW, "GET, HEAD")
            .body(String::new()),
        _ => response.status(StatusCode::NOT_FOUND).body(String::new()),
    };
    response.expect("a response of constant parts")
}

/// wit-bindgen's bindings of the world in `world.wit`, and the export of [`App`].
mod bindings {
    use super::App;

    wit_bindgen::generate!({
        path: ".",
        world: "app:esther-research/esther-research",
        with: {
            "wasi:clocks/types@0.3.2": ::wasip3::clocks::types,
            "wasi:http/types@0.3.2": ::wasip3::http::types,
        },
    });

    export!(App with_types_in self);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_answered_at_the_root_alone_as_html_to_get_and_head() {
        let page = answer(&Method::GET, "/");
        assert_eq!(page.status(), StatusCode::OK);
        assert_eq!(page.headers()[CONTENT_TYPE], "text/html; charset=utf-8");
        assert_eq!(page.body(), PAGE);
        assert_eq!(answer(&Method::HEAD, "/").status(), StatusCode::OK);
        let post = answer(&Method::POST, "/");
        assert_eq!(post.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(post.headers()[ALLOW], "GET, HEAD");
        for path in ["/index.html", "/missing", "//"] {
            assert_eq!(answer(&Method::GET, path).status(), StatusCode::NOT_FOUND);
        }
    }
}
