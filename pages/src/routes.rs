use axum::{
    extract::Query,
    response::{IntoResponse, Response},
};
use axum_htmx::HxRequest;
use serde::Deserialize;
use shared::{
    db::{
        certificates::{count_certificates, get_certificates_paginated},
        get_connection,
        resumes::get_resume,
    },
    errors::Result,
    partials::WithPartials,
};

use crate::templates::{
    fragments::{Certificates, Home, Projects, Resume},
    CertificatesPage, HomePage, ProjectsPage, ResumePage,
};

pub(crate) async fn home(HxRequest(hx): HxRequest) -> Response {
    if hx {
        Home.into_response()
    } else {
        HomePage::default().into_response()
    }
}

pub(crate) async fn projects(HxRequest(hx): HxRequest) -> Response {
    if hx {
        Projects.into_response()
    } else {
        ProjectsPage::default().into_response()
    }
}

#[derive(Deserialize)]
pub(crate) struct PageQuery {
    page: Option<i64>,
    count: Option<i64>,
}

pub(crate) async fn certificates_paginated(
    HxRequest(hx): HxRequest,
    Query(params): Query<PageQuery>,
) -> Result<Response> {
    let conn = get_connection()?;

    let page = params.page.unwrap_or(1);
    let count = params.count.unwrap_or(10);

    let certificates = get_certificates_paginated(&conn, page, count)?;

    let total_pages = (count_certificates(&conn)? as f32 / count as f32).ceil() as u32;
    let page = page as u32;

    let templ = Certificates {
        certificates,
        page,
        total_pages,
    };

    let response = if hx {
        // templ.into_response()

        WithPartials::new(templ)
            .build()?
            .into_response()
    } else {
        CertificatesPage([].into(), templ).into_response()
    };

    Ok(response)
}

pub async fn resume(HxRequest(hx): HxRequest) -> Result<Response> {
    let conn = get_connection()?;
    let resume = get_resume(&conn)?;

    let templ = Resume { id: resume.id };

    if hx {
        Ok(templ.into_response())
    } else {
        Ok(ResumePage([].into(), templ).into_response())
    }
}
