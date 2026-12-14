mod feature_example;
mod preview;
// ruvex:modules

use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/api/v1/example").configure(feature_example::configure));
    // ruvex:features
}
