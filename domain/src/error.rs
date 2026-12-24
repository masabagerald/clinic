use chrono::NaiveDate;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("invalid clinic number '{0}' (expected CLN- followed by 6 digits)")]
    InvalidClinicNumber(String),

    #[error("patient name cannot be empty")]
    EmptyName,

    #[error("date of birth {0} is in the future")]
    BirthDateInFuture(NaiveDate),
}
