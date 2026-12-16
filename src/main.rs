
mod application;
mod modules;
mod infrastructure;
mod config;

#[tokio::main]
async fn main() {
    let config = config::Config::load().expect("Failed to load configuration");

    let app = application::create_app(config);

    // Getting address and port from command, config or default
    let args: Vec<String> = std::env::args().collect();

    let addr = args.iter()
        .position(|arg| arg == "--addr")
        .and_then(|i| args.get(i + 1))
        .cloned()
        //.or_else(|| config.getAddr())
        .unwrap_or_else(|| "127.0.0.1".to_string());

    let port = args.iter()
        .position(|arg| arg == "--port")
        .and_then(|i| args.get(i + 1))
        .cloned()
        //.or_else(|| config.getPort())
        .unwrap_or_else(|| "3000".to_string());

    let address = format!("{}:{}", addr, port);

    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("Failed to bind TCP listener");

    println!("Server running at {}", address);

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
