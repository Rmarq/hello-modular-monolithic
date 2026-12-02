
use std::sync::Arc;
use crate::infrastructure::panic_helper::handle_panic;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get}, // , post not needed unless first in a route().
    Json, Router,
};

use serde::Deserialize;

use crate::modules::world::{
    application::WorldService,
    domain::{World, WorldError},
};

/// Creates the World module's REST router.
pub fn router(world_service: Arc<dyn WorldService>) -> Router {
    Router::new()
        .route("/", get(get_all_worlds).post(create_world))
        .with_state(world_service)
}

/// GET /api/worlds
async fn get_all_worlds(State(service): State<Arc<dyn WorldService>>,) 
-> Result<Json<Vec<World>>, WorldError> {
    println!("get_all_worlds");
    let worlds = handle_panic(service.get_all_worlds()).await?;

    Ok(Json(worlds))
}

/// POST /api/worlds
async fn create_world(
    State(service): State<Arc<dyn WorldService>>,
    Json(request): Json<CreateWorldRequest>,
) -> Result<(StatusCode, Json<World>), WorldError> {
    println!("create_world");
    //let world = service.create_world(request.text).await?;
    let world = handle_panic(service.create_world(request.text)).await?;

    Ok((StatusCode::CREATED, Json(world)))
}

#[derive(Debug, Deserialize)]
struct CreateWorldRequest {
    text: String,
}

/// Converts module errors into HTTP responses.
impl IntoResponse for WorldError {
    fn into_response(self) -> Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                message: self.message,
            }),
        )
            .into_response()
    }
}

#[derive(serde::Serialize)]
struct ErrorResponse {
    message: String,
}
