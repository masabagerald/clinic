use chrono::NaiveDate;
use thiserror::Error;

use crate::visit::VisitId;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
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
}
