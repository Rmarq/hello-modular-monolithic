
use std::sync::Arc;

use axum::{
    http::header,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};

use crate::modules::world::{
    api as world_api,
    mock::MockWorldService,
    application::WorldServiceImpl,
};

use crate::modules::greeting::{
    api as greeting_api,
    mock::MockGreetingService,
    application::GreetingServiceImpl,
};

// Serve the frontend HTML.
async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

// Serve the frontend CSS.
async fn styles() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../static/style.css"),
    )
}

// Serve the frontend JavaScript.
async fn scripts() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/javascript; charset=utf-8")],
        include_str!("../static/app.js"),
    )
}

// Assemble the application.
pub fn create_app() -> Router {
    // Initialize the World module using its mock implementation.
    //let world_service = Arc::new(WorldServiceImpl);
    let world_service = Arc::new(MockWorldService::new());
    //let greeting_service = Arc::new(GreetingServiceImpl);
    let greeting_service = Arc::new(MockGreetingService::new());

    // Register the frontend and the World module API.
    Router::new()
        .route("/", get(index))
        .route("/style.css", get(styles))
        .route("/app.js", get(scripts))
        .nest("/api/worlds", world_api::router(world_service))
        .nest("/api/greetings", greeting_api::router(greeting_service))
}
