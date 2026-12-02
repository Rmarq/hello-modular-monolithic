use std::panic::AssertUnwindSafe;
use futures::FutureExt;

// Executes an asynchronous operation and converts panics into an error.
pub async fn handle_panic<T, E, F>(future: F) -> Result<T, E>
where
    F: std::future::Future<Output = Result<T, E>>,
    E: From<String>,
{
    match AssertUnwindSafe(future).catch_unwind().await {
        Ok(result) => result,
        Err(panic_info) => {
            let panic_message = if let Some(message) = panic_info.downcast_ref::<String>() {
                message.clone()
            } else if let Some(message) = panic_info.downcast_ref::<&str>() {
                message.to_string()
            } else {
                "Unknown panic message".to_string()
            };

            Err(format!("Module panic: {}", panic_message).into())
        }
    }
}