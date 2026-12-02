
mod application;
mod modules;
mod infrastructure;
mod config;

#[tokio::main]
async fn main() {
    let config = config::Config::load().expect("Failed to load configuration");

    let app = application::create_app(config);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind TCP listener");

    println!("Server running at http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
