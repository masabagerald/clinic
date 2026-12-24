use std::{fmt, str::FromStr};

use chrono::{Datelike, NaiveDate};

use crate::error::DomainError;

// A clinic number such as CLN-000123. Always valid once created.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClinicNumber(String);

impl ClinicNumber {
    /// The clinic number for the n-th registered patient.
    pub fn from_sequence(n: u32) -> Self {
        ClinicNumber(format!("CLN-{n:06}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for ClinicNumber {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || DomainError::InvalidClinicNumber(s.to_string());
        let digits = s.strip_prefix("CLN-").ok_or_else(invalid)?;
        if digits.len() == 6 && digits.chars().all(|c| c.is_ascii_digit()) {
            Ok(ClinicNumber(s.to_string()))
        } else {
            Err(invalid())
        }
    }
}

impl fmt::Display for ClinicNumber {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatientName(String);

impl PatientName {
    pub fn new(full_name: &str) -> Result<Self, DomainError> {
        let trimed = full_name.trim();

        if trimed.is_empty() {
            return Err(DomainError::EmptyName);
        }

        Ok(PatientName(trimed.to_string()))
    }

    pub fn as_string(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PatientName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Female,
    Male,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Patient {
    clinic_no: ClinicNumber,
    name: PatientName,
    sex: Gender,
    dob: NaiveDate,
    phone: Option<String>,
}

impl Patient {
    pub fn register(
        clinic_no: ClinicNumber,
        name: PatientName,
        sex: Gender,
        dob: NaiveDate,
        phone: Option<String>,
        today: NaiveDate,
    ) -> Result<Self, DomainError> {
        if dob > today {
            return Err(DomainError::BirthDateInFuture(dob));
        }

        Ok(Patient {
            clinic_no,
            name,
            sex,
            dob,
            phone,
        })
    }

    pub fn age_on(&self, today: NaiveDate) -> u32 {
        let dob = self.dob;
        let mut age = today.year() - dob.year();
        if (today.month(), today.day()) < (dob.month(), dob.day()) {
            age -= 1;
        }
        age.max(0) as u32
    }

    pub fn clinic_number(&self) -> &ClinicNumber {
        &self.clinic_no
    }

    pub fn name(&self) -> &PatientName {
        &self.name
    }
    pub fn sex(&self) -> &Gender {
        &self.sex
    }
    pub fn dob(&self) -> &NaiveDate {
        &self.dob
    }

    pub fn phone(&self) -> Option<&str> {
        self.phone.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn register(dob: NaiveDate, today: NaiveDate) -> Result<Patient, DomainError> {
        Patient::register(
            ClinicNumber::from_sequence(1),
            PatientName::new("Akello Grace").unwrap(),
            Gender::Female,
            dob,
            None,
            today,
        )
    }

    #[test]
    fn clinic_number_from_sequence_is_padded() {
        assert_eq!(ClinicNumber::from_sequence(123).to_string(), "CLN-000123");
    }

    #[test]
    fn clinic_number_parses_valid_text() {
        let number: ClinicNumber = "CLN-000123".parse().unwrap();
        assert_eq!(number.as_str(), "CLN-000123");
    }

    #[test]
    fn clinic_number_rejects_bad_text() {
        for bad in ["CLN-12", "CLN-00012a", "XYZ-000123", ""] {
            assert!(bad.parse::<ClinicNumber>().is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn name_is_trimmed() {
        let name = PatientName::new("  Akello Grace ").unwrap();
        assert_eq!(name.as_string(), "Akello Grace");
    }

    #[test]
    fn blank_name_is_rejected() {
        assert_eq!(PatientName::new("   "), Err(DomainError::EmptyName));
    }

    #[test]
    fn birth_date_in_future_is_rejected() {
        let result = register(date(2027, 1, 1), date(2026, 12, 22));
        assert_eq!(
            result,
            Err(DomainError::BirthDateInFuture(date(2027, 1, 1)))
        );
    }

    #[test]
    fn age_counts_completed_years() {
        let patient = register(date(1990, 6, 15), date(2026, 12, 22)).unwrap();
        assert_eq!(patient.age_on(date(2026, 6, 14)), 35);
        assert_eq!(patient.age_on(date(2026, 6, 15)), 36);
    }
}
