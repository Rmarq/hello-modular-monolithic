
use std::sync::Arc;
use crate::infrastructure::panic_helper::handle_panic;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get},
    Json, Router,
};

use serde::Deserialize;

use crate::modules::greeting::{
    interface::GreetingServiceInterface,
    domain::{Greeting, GreetingError},
};

/// Creates the Greeting module's REST router.
pub fn router(greeting_service: Arc<dyn GreetingServiceInterface>) -> Router {
    Router::new()
        .route("/", get(get_all_greetings).post(create_greeting))
        .with_state(greeting_service)
}

/// GET /api/greetings
async fn get_all_greetings(
    State(service): State<Arc<dyn GreetingServiceInterface>>,
) -> Result<Json<Vec<Greeting>>, GreetingError> {
    println!("get_all_greetings");
    //let greetings = service.get_all_greetings().await?;
    let greetings = handle_panic(service.get_all_greetings()).await?;

    Ok(Json(greetings))
}

/// POST /api/greetings
async fn create_greeting(
    State(service): State<Arc<dyn GreetingServiceInterface>>,
    Json(request): Json<CreateGreetingRequest>,
) -> Result<(StatusCode, Json<Greeting>), GreetingError> {
    println!("create_greeting");
    //let greeting = service.create_greeting(request.text).await?;
    let greeting = handle_panic(service.create_greeting(request.text)).await?;

    Ok((StatusCode::CREATED, Json(greeting)))
}

#[derive(Debug, Deserialize)]
struct CreateGreetingRequest {
    text: String,
}

/// Converts module errors into HTTP responses.
impl IntoResponse for GreetingError {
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
