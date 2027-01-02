use axum::routing::get;
use axum::{Json, Router};
use chrono::{Local, NaiveDate};
use clinic_domain::error::DomainError;
use clinic_domain::patient::{Patient, PatientName, Gender};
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

/// Copy what the outside world may see from a patient.
fn to_response(patient: &Patient, today: NaiveDate) -> PatientResponse {
    PatientResponse {
        clinic_number: patient.clinic_number().to_string(),
        name: patient.name().to_string(),
        age: patient.age_on(today), // TODO: work out the real age
    }
}

/// A date written directly in our own code.
fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("a real date")
}

/// Invented patients, until we have a database.
fn example_patients(today: NaiveDate) -> Result<Vec<Patient>, DomainError> {
    let akello = Patient::register(
        "CLN-000001".parse()?,
        PatientName::new("Akello Grace")?,
        Gender::Female,
        date(1990, 6, 15),
        None,
        today,
    )?;
    let okello = Patient::register(
        "CLN-000002".parse()?,
        PatientName::new("Okello James")?,
        Gender::Male,
        date(2018, 3, 10),
        None,
        today,
    )?;
    Ok(vec![akello, okello])
}

/// Answers GET /patients with a list.
async fn list_patients() -> Json<Vec<PatientResponse>> {
    let today = Local::now().date_naive();
    let patients = example_patients(today).expect("the example patients are valid");
    Json(patients.iter().map(|p| to_response(p, today)).collect())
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
