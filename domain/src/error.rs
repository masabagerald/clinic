use chrono::NaiveDate;
use thiserror::Error;
 
use crate::staff::{Action, Role};
use crate::visit::VisitId;
 
#[derive(Debug, Clone, PartialEq, Error)]
pub enum DomainError {
    #[error("invalid clinic number '{0}' (expected CLN- followed by 6 digits)")]
    InvalidClinicNumber(String),
    #[error("patient name cannot be empty")]
    EmptyName,
    #[error("date of birth {0} is in the future")]
    BirthDateInFuture(NaiveDate),
    #[error("visit {visit:?} is {stage}; cannot {action}")]
    InvalidVisitTransition {
        visit: VisitId,
        stage: &'static str,
        action: &'static str,
    },
    #[error("visit reason cannot be empty")]
    EmptyReason,
    #[error("cancellation reason cannot be empty")]
    EmptyCancellationReason,
    #[error("diagnosis cannot be empty")]
    EmptyDiagnosis,
    #[error("payment of {paid} UGX does not match charges of {due} UGX")]
    PaymentMismatch { paid: u64, due: u64 },
 
    #[error("temperature {0} °C is outside 30–45 °C")]
    TemperatureOutOfRange(f32),
    #[error("blood pressure {systolic}/{diastolic} is not a possible reading")]
    InvalidBloodPressure { systolic: u16, diastolic: u16 },
    #[error("pulse {0} is outside 20–250 beats per minute")]
    PulseOutOfRange(u16),
    #[error("weight {0} kg is outside 0.3–400 kg")]
    WeightOutOfRange(f32),
 
    #[error("role {role:?} is not allowed to do {action:?}")]
    NotAllowed { role: Role, action: Action },
}
 
