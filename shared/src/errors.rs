use askama::Template;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum_extra::extract::multipart::MultipartError;
use axum_htmx::{HxRedirect, HxReswap, HxRetarget, SwapOption};
use http::StatusCode;

pub type Result<T, E = AppError> = core::result::Result<T, E>;

use AppError::*;

#[derive(Template, Debug, Clone)]
#[template(path = "components/error.html")]
pub enum AppError {
    /// 301
    Redirect { url: &'static str, hx: bool },

    /// 400
    BadRequest,
    /// 401
    Unauthorized,
    /// 403
    Forbidden(Box<str>),
    /// 404
    NotFound,

    /// 500
    ISE(Box<str>),
}

impl AppError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            AppError::Redirect { hx, .. } => {
                if *hx {
                    StatusCode::OK
                } else {
                    StatusCode::TEMPORARY_REDIRECT
                }
            }
            BadRequest => StatusCode::BAD_REQUEST,
            Unauthorized => StatusCode::UNAUTHORIZED,
            Forbidden(_) => StatusCode::FORBIDDEN,
            NotFound => StatusCode::NOT_FOUND,

            ISE(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn code(&self) -> u16 {
        self.status_code().as_u16()
    }

    pub fn message(&self) -> &str {
        match self {
            AppError::Redirect { .. } => "",
            BadRequest => "Bad Request",
            Unauthorized => "Unauthorized",
            Forbidden(msg) => msg,
            NotFound => "Not Found",

            ISE(msg) => msg,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Redirect { url, hx } => {
                if hx {
                    (StatusCode::OK, HxRedirect(url.to_string()), ()).into_response()
                } else {
                    Redirect::to(url).into_response()
                }
            }
            err => (
                err.status_code(),
                HxRetarget("#toasts".to_string()),
                HxReswap(SwapOption::BeforeEnd),
                Html(
                    err.render()
                        .unwrap_or("Error rendering error page".to_string()),
                ),
            )
                .into_response(),
        }
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        eprintln!("internal error: {e:#}");
        ISE(e.to_string().into_boxed_str())
    }
}

impl From<MultipartError> for AppError {
    fn from(e: MultipartError) -> Self {
        eprintln!("multipart error: {e}");
        BadRequest
    }
}

