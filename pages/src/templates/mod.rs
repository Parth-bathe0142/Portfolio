use std::ops::Deref;

use askama::Template;
use askama_web::WebTemplate;
use shared::errors::AppError;

use crate::templates::fragments::{Certificates, Resume};

pub mod fragments;

#[derive(Template, WebTemplate, Default)]
#[template(path = "pages/home.html")]
pub struct HomePage(pub Box<[AppError]>);

#[derive(Template, WebTemplate, Default)]
#[template(path = "pages/projects.html")]
pub struct ProjectsPage(pub Box<[AppError]>);

#[derive(Template, WebTemplate)]
#[template(path = "pages/certificates.html")]
pub struct CertificatesPage(pub Box<[AppError]>, pub Certificates);

impl Deref for CertificatesPage {
    type Target = Certificates;
    fn deref(&self) -> &Self::Target {
        &self.1
    }
}

#[derive(Template, WebTemplate, Default)]
#[template(path = "pages/not_found.html")]
pub struct NotFoundPage(pub Box<[AppError]>);

#[derive(Template, WebTemplate)]
#[template(path = "pages/resume.html")]
pub struct ResumePage(pub Box<[AppError]>, pub Resume);

impl Deref for ResumePage {
    type Target = Resume;
    fn deref(&self) -> &Self::Target {
        &self.1
    }
}
