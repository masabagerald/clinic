use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;

/// Answers GET /
async fn home() -> &'static str {
    "Welcome to the clinic API\n"
}

/// Answers GET /health: a quick way to check that the server is running.
async fn health() -> &'static str {
    "ok\n"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/health", get(health));

    let listener = TcpListener::bind("127.0.0.1:3001").await.unwrap();
    println!("Listening on http://127.0.0.1:3001 (Ctrl+C to stop)");
    axum::serve(listener, app).await.unwrap();
}