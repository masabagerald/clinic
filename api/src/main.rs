use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use tokio::net::TcpListener;

/// What we send back about a patient.
#[derive(Serialize)]
struct PatientResponse {
    clinic_number: String,
    name: String,
    age: u32,
}

/// Answers GET /
async fn home() -> &'static str {
    "Welcome to the clinic API\n"
}

/// Answers GET /health: a quick way to check that the server is running.
async fn health() -> &'static str {
    "ok\n"
}

/// Answers GET /patients with a list. These patients are invented.
async fn list_patients() -> Json<Vec<PatientResponse>> {
    let patients = vec![
        PatientResponse {
            clinic_number: "CLN-000001".to_string(),
            name: "Akello Grace".to_string(),
            age: 36,
        },
        PatientResponse {
            clinic_number: "CLN-000002".to_string(),
            name: "Okello James".to_string(),
            age: 8,
        },
    ];
    Json(patients)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/patients", get(list_patients))
        .route("/health", get(health));

    let listener = TcpListener::bind("127.0.0.1:3001").await.unwrap();
    println!("Listening on http://127.0.0.1:3001 (Ctrl+C to stop)");
    axum::serve(listener, app).await.unwrap();
}