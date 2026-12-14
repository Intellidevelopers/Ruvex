use super::preview::Query;
use actix_web::{web, HttpResponse};

pub(super) fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/preview", web::get().to(preview));
}

async fn preview(query: web::Query<Query>) -> HttpResponse {
    match query.into_inner().preview() {
        Some(preview) => HttpResponse::Ok().json(preview),
        None => HttpResponse::BadRequest().finish(),
    }
}
