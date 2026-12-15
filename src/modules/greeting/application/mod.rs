
// Application layer
mod application;
mod application_mock;

pub use application::GreetingServiceImpl;
pub use application_mock::MockGreetingService;
