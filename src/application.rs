
use std::sync::Arc;

use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

use crate::config::{Config, Implementation};
use crate::modules::greeting::{
    api as greeting_api,
    application::GreetingService,
    mock::MockGreetingService,
    application::GreetingServiceImpl,
};
use crate::modules::world::{
    api as world_api,
    application::WorldService,
    mock::MockWorldService,
    application::WorldServiceImpl,
};

// Assemble the application.
pub fn create_app(config: Config) -> Router {
    // Initialize the World module using its mock implementation.
    //let world_service = Arc::new(WorldServiceImpl);
    //let world_service = Arc::new(MockWorldService::new());
    //let greeting_service = Arc::new(GreetingServiceImpl);
    //let greeting_service = Arc::new(MockGreetingService::new());

    // Select World implementation.
    let world_service: Arc<dyn WorldService> =
        match config.modules.world.implementation {
            Implementation::Mock => Arc::new(MockWorldService::new()),
            Implementation::Real => Arc::new(WorldServiceImpl),
        };

    // Select Greeting implementation.
    let greeting_service: Arc<dyn GreetingService> =
        match config.modules.greeting.implementation {
            Implementation::Mock => Arc::new(MockGreetingService::new()),
            Implementation::Real => Arc::new(GreetingServiceImpl),
        };

    // Register the frontend and the World module API.
    Router::new()
        // Serve the frontend HTML at /
        .route_service("/", ServeFile::new("static/index.html"))
        // Serve static files under /public/
        .nest_service("/public", ServeDir::new("static"))
        // Register module APIs
        .nest("/api/worlds", world_api::router(world_service))
        .nest("/api/greetings", greeting_api::router(greeting_service))
}
