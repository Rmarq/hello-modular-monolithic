
// Interface layer
mod api;
mod interface;

pub use api::router as greeting_router;
pub use interface::GreetingServiceInterface;
