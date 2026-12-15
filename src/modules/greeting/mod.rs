
// Interface layer
mod interface;

// Application layer
mod application;

// Domain layer
pub mod domain;

// Data layer
mod repository;

// Public exports
// Interface layer
pub use interface::greeting_router;
pub use interface::GreetingServiceInterface;
// Application layer
pub use application::GreetingServiceImpl;
pub use application::MockGreetingService;
