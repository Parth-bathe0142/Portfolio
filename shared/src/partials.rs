use std::ops::Deref;

use askama::Template;
use askama_web::WebTemplate;
use axum::response::Html;

use crate::errors::{AppError, Result};

pub trait Partial: Template + Deref {}
impl<T> Partial for T where T: Template + Deref {}

pub struct WithPartials(askama::Result<String>);
impl WithPartials {
    pub fn new(main: impl Template) -> Self {
        Self(main.render())
    }

    pub fn with(mut self, partial: impl Partial) -> Self {
        self.0 = self.0.and_then(|str| Ok(str + partial.render()?.as_str()));
        self
    }

    pub fn with_option(self, partial: Option<impl Partial>) -> Self {
        if let Some(partial) = partial {
            self.with(partial)
        } else {
            self
        }
    }

    pub fn build(self) -> Result<Html<String>> {
        Ok(Html(self.0.map_err(|_| {
            AppError::ISE("Failed to render template".into())
        })?))
    }
}

#[derive(Template, WebTemplate)]
#[template(path = "components/partials/error_partial.html")]
pub struct ErrorPartial(pub AppError);

impl Deref for ErrorPartial {
    type Target = AppError;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
