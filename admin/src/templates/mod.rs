use std::ops::Deref;

use askama::Template;
use askama_web::WebTemplate;
use shared::errors::AppError;

use crate::templates::fragments::{CertContainer, Resume};

pub mod fragments;

#[derive(Template, WebTemplate, Default)]
#[template(path = "pages/admin/auth.html")]
pub struct AuthPage(pub Box<[AppError]>, pub bool);

#[derive(Template, WebTemplate, Default)]
#[template(path = "pages/admin/home.html")]
pub struct HomePage(pub Box<[AppError]>);

#[derive(Template, WebTemplate)]
#[template(path = "pages/admin/certificates.html")]
pub struct CertPage(pub Box<[AppError]>, pub CertContainer);
impl Deref for CertPage {
	type Target = CertContainer;

	fn deref(&self) -> &Self::Target {
    	&self.1
	}
}

#[derive(Template, WebTemplate)]
#[template(path = "pages/admin/resume.html")]
pub struct ResumePage(pub Box<[AppError]>, pub Resume);
impl Deref for ResumePage {
    type Target = Resume;

    fn deref(&self) -> &Self::Target {
        &self.1
    }
}