mod feature_example;
mod preview;
// ruvex:modules

use axum::Router;

pub fn router() -> Router {
    let router = Router::new().nest("/api/v1/example", feature_example::router());
    // ruvex:features
    router
}
