use axum::{
    extract::{Path, Query}, response::{IntoResponse, Response},
};
use axum_extra::extract::Multipart;
use axum_htmx::HxRequest;
use http::StatusCode;
use serde::Deserialize;
use shared::{
    auth::extractor::AdminOnly, db::{
        CertificateMeta, certificates::{
            Image, add_certificate, count_certificates, delete_certificate as delete_certificate_db, edit_certificate, get_categories, get_certificates_paginated,
        }, get_connection, resumes::{Resume as ResumeModel, delete_old, get_resume, set_resume}, user::get_admin,
    }, errors::{AppError, Result}, partials::{ErrorPartial, WithPartials},
};

use crate::templates::{
    fragments::{CertContainer, CertTable, Home, Resume},
    AuthPage, CertPage, HomePage, ResumePage,
};

pub async fn auth_page() -> Result<AuthPage, AppError> {
    let conn = get_connection()?;
    let admin = get_admin(&conn)?;

    Ok(AuthPage([].into(), admin.is_some()))
}

pub async fn home(_: AdminOnly, HxRequest(hx): HxRequest) -> Result<Response, AppError> {
    if hx {
        Ok(Home.into_response())
    } else {
        Ok(HomePage::default().into_response())
    }
}

pub async fn get_certificates_page(
    _: AdminOnly,
    HxRequest(hx): HxRequest,
) -> Result<Response, AppError> {
    let conn = get_connection()?;
    let certificates = get_certificates_paginated(&conn, 1, 10)?;
    let categories = get_categories(&conn)?;

    let total_pages = count_certificates(&conn)? as f32 / 10.;
    let total_pages = total_pages.ceil() as u32;

    let templ = CertContainer {
        categories,
        certificates,
        page: 1,
        total_pages,
    };

    if hx {
        Ok(templ.into_response())
    } else {
        Ok(CertPage([].into(), templ).into_response())
    }
}

#[derive(Deserialize)]
pub(crate) struct PageQuery {
    page: Option<i64>,
    count: Option<i64>,
}

pub async fn get_certificates_table(
    _: AdminOnly,
    Query(query): Query<PageQuery>,
    HxRequest(hx): HxRequest,
) -> Result<Response, AppError> {
    let page = query.page.unwrap_or(1);

    let conn = get_connection()?;
    let certificates = get_certificates_paginated(&conn, page, 10)?;
    let categories = get_categories(&conn)?;

    let page = page as u32;
    let total_pages = count_certificates(&conn)? as f32 / 10.;
    let total_pages = total_pages.ceil() as u32;

    if hx {
        Ok(CertTable {
            certificates,
            page,
            total_pages,
        }
        .into_response())
    } else {
        Ok(CertPage(
            [].into(),
            CertContainer {
                certificates,
                categories,
                page,
                total_pages,
            },
        )
        .into_response())
    }
}

pub async fn new_certificate(
    _admin: AdminOnly,
    HxRequest(hx): HxRequest,
    Query(query): Query<PageQuery>,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    let (mut name, mut issuer, mut date, mut category, mut image) = (None, None, None, None, None);

    while let Some(field) = multipart.next_field().await? {
        let field_name = field.name().map(str::to_owned);
        match field_name.as_deref() {
            Some("name") => name = Some(field.text().await?),
            Some("issuer") => issuer = Some(field.text().await?),
            Some("date") => date = Some(field.text().await?),
            Some("category") => category = Some(field.text().await?),
            Some("image") => {
                let bytes = field.bytes().await?;

                if !bytes.is_empty() {
                    image = Some(bytes);
                }
            }
            _ => {}
        }
    }

    let conn = get_connection()?;

    let mut error = None;

    if let (Some(name), Some(issuer), Some(date), Some(category), Some(image)) =
        (name, issuer, date, category, image)
    {
        let cert = CertificateMeta {
            id: None,
            name,
            issuer,
            date,
            category,
        };
        let image = Image {
            id: None,
            data: image.to_vec(),
        };
        add_certificate(&conn, cert, image)?;
    } else {
        error = Some(AppError::BadRequest)
    }

    let page = query.page.unwrap_or(1);
    let count = query.count.unwrap_or(10);

    let total_pages = (count_certificates(&conn)? as f32 / count as f32).ceil() as u32;
    let certificates = get_certificates_paginated(&conn, 1, 10)?;
    let categories = get_categories(&conn)?;

    if hx {
        Ok(WithPartials::new(CertTable {
            certificates,
            page: page as u32,
            total_pages,
        })
        .with_option(error.map(ErrorPartial))
        .build()
        .into_response())
    } else {
        Ok(CertPage(
            error.map(|e| [e].into()).unwrap_or([].into()),
            CertContainer {
                categories,
                certificates,
                page: page as u32,
                total_pages,
            },
        )
        .into_response())
    }
}

pub async fn update_certificate(
    _admin: AdminOnly,
    HxRequest(hx): HxRequest,
    Path(id): Path<i64>,
    Query(query): Query<PageQuery>,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    let (mut name, mut issuer, mut date, mut category, mut image) = (None, None, None, None, None);

    while let Some(field) = multipart.next_field().await? {
        let field_name = field.name().map(str::to_owned);
        match field_name.as_deref() {
            Some("name") => name = Some(field.text().await?),
            Some("issuer") => issuer = Some(field.text().await?),
            Some("date") => date = Some(field.text().await?),
            Some("category") => category = Some(field.text().await?),
            Some("image") => {
                let bytes = field.bytes().await?;

                // An empty file input means "keep the current image"
                if !bytes.is_empty() {
                    image = Some(bytes);
                }
            }
            _ => {}
        }
    }

    let image = image.map(|bytes| Image {
        id: None,
        data: bytes.to_vec(),
    });

    let (cert, valid) = match (name, issuer, date, category) {
        (Some(name), Some(issuer), Some(date), Some(category)) => (
            Some(CertificateMeta {
                id: None,
                name,
                issuer,
                date,
                category,
            }),
            true,
        ),
        (None, None, None, None) => (None, image.is_some()),
        _ => (None, false),
    };

    let conn = get_connection()?;

    let mut error = None;

    if valid {
        edit_certificate(&conn, id, cert, image)?;
    } else {
        error = Some(AppError::BadRequest);
    }

    let page = query.page.unwrap_or(1);
    let count = query.count.unwrap_or(10).max(1);

    let total_pages = (count_certificates(&conn)? as f32 / count as f32).ceil() as u32;
    let certificates = get_certificates_paginated(&conn, page as _, count as _)?;

    if hx {
        Ok(WithPartials::new(CertTable {
            certificates,
            page: page as u32,
            total_pages,
        })
        .with_option(error.map(ErrorPartial))
        .build()
        .into_response())
    } else {
        let categories = get_categories(&conn)?;

        Ok(CertPage(
            error.map(|e| [e].into()).unwrap_or([].into()),
            CertContainer {
                categories,
                certificates,
                page: page as u32,
                total_pages,
            },
        )
        .into_response())
    }
}

pub async fn delete_certificate(_: AdminOnly, Path(id): Path<i64>) -> Result<Response, AppError> {
    let conn = get_connection()?;

    delete_certificate_db(&conn, id)?;

    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn get_resume_page(_: AdminOnly, HxRequest(hx): HxRequest) -> Result<Response> {
    let conn = get_connection()?;

    Ok(match (get_resume(&conn), hx) {
        (Ok(resume), true) => Resume { id: resume.id }.into_response(),
        (Ok(resume), false) => ResumePage([].into(), Resume { id: resume.id }).into_response(),

        (Err(AppError::NotFound), false) => {
            ResumePage([].into(), Resume { id: None }).into_response()
        }

        (Err(err), true) => ErrorPartial(err).into_response(),
        (Err(err), false) => err.into_response(),
    })
}

pub async fn add_resume(
    _: AdminOnly,
    HxRequest(hx): HxRequest,
    mut multipart: Multipart,
) -> Result<Response> {
    let conn = get_connection()?;

    let mut doc = None;

    while let Some(field) = multipart.next_field().await? {
        let field_name = field.name().map(str::to_owned);
        match field_name.as_deref() {
            Some("doc") => {
                let bytes = field.bytes().await?;

                if !bytes.is_empty() {
                    doc = Some(bytes);
                }
            }
            _ => {}
        }
    }

    let Some(doc) = doc else {
        return Err(AppError::BadRequest);
    };

    let resume = ResumeModel::new(doc.to_vec());
    let id = set_resume(resume, &conn)?;

    let templ = Resume { id: Some(id) };

    if hx {
        Ok(templ.into_response())
    } else {
        Ok(ResumePage([].into(), templ).into_response())
    }
}

pub async fn delete_old_resumes(_: AdminOnly) -> Result<Response> {
    let conn = get_connection()?;
    delete_old(&conn)?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
