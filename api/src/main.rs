use std::time::{Duration, Instant};

use tokio::time::sleep;

/// Pretend to ask a database for a patient's name. Takes 2 seconds.
async fn find_patient() -> String {
    println!("patient: asking...");
    sleep(Duration::from_secs(2)).await;
    println!("patient: got it");
    "Akello Grace".to_string()
}

/// Pretend to ask a database how many visits they have had. Takes 1 second.
async fn count_visits() -> u32 {
    println!("visits:  asking...");
    sleep(Duration::from_secs(1)).await;
    println!("visits:  got it");
    3
}

#[tokio::main]
async fn main() {
    let start = Instant::now();

    let (patient, visits) = tokio::join!(find_patient(), count_visits());
    let seconds = start.elapsed().as_secs_f32();
    println!("{patient} has had {visits} visits (took {seconds:.1} seconds)");
}
