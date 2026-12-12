use actix_web::{get, HttpResponse};

#[get("/health")]
pub async fn health() -> HttpResponse {
    HttpResponse::Ok().body("ok")
}

#[get("/slug/{title}")]
pub async fn slug(title: actix_web::web::Path<String>) -> HttpResponse {
    match crate::slug::from_title(&title) {
        Some(value) => HttpResponse::Ok().body(value),
        None => HttpResponse::BadRequest().body("Provide a title containing letters or digits"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};

    #[actix_web::test]
    async fn reports_health() {
        let app = test::init_service(App::new().service(health)).await;
        let request = test::TestRequest::get().uri("/health").to_request();
        assert_eq!(
            test::call_and_read_body(&app, request).await.as_ref(),
            b"ok"
        );
    }
}
