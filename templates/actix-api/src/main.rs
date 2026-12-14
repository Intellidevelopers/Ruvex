mod features;
mod routes;
mod slug;

use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let address = std::env::var("LISTEN_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let server = HttpServer::new(|| {
        App::new()
            .service(routes::health)
            .service(routes::slug)
            .configure(features::configure)
    })
        .bind(&address)?;
    eprintln!("Listening on {address}");
    server.run().await
}
