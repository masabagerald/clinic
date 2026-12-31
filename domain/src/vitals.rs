use std::fmt;
use std::ops::RangeInclusive;

use crate::error::DomainError;

/// A body temperature in °C. Always a plausible reading once created.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Temperature(f32);

impl Temperature {
    const PLAUSIBLE: RangeInclusive<f32> = 30.0..=45.0;

    pub fn from_celsius(value: f32) -> Result<Self, DomainError> {
        if Self::PLAUSIBLE.contains(&value) {
            Ok(Temperature(value))
        } else {
            Err(DomainError::TemperatureOutOfRange(value))
        }
    }

    pub fn celsius(self) -> f32 {
        self.0
    }
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1} °C", self.0)
    }
}

/// Heartbeats per minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pulse(u16);

impl Pulse {
    pub fn from_bpm(value: u16) -> Result<Self, DomainError> {
        if (20..=250).contains(&value) {
            Ok(Pulse(value))
        } else {
            Err(DomainError::PulseOutOfRange(value))
        }
    }

    pub fn bpm(self) -> u16 {
        self.0
    }
}

/// A blood pressure reading, such as 120/80.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BloodPressure {
    systolic: u16,
    diastolic: u16,
}

impl BloodPressure {
    pub fn new(systolic: u16, diastolic: u16) -> Result<Self, DomainError> {
        if (40..=300).contains(&systolic) && (20..=200).contains(&diastolic) && systolic > diastolic
        {
            Ok(BloodPressure {
                systolic,
                diastolic,
            })
        } else {
            Err(DomainError::InvalidBloodPressure {
                systolic,
                diastolic,
            })
        }
    }

    pub fn systolic(self) -> u16 {
        self.systolic
    }

    pub fn diastolic(self) -> u16 {
        self.diastolic
    }
}

impl fmt::Display for BloodPressure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/{}", self.systolic, self.diastolic)
    }
}

/// Body weight in kilograms.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Weight(f32);

impl Weight {
    pub fn from_kg(value: f32) -> Result<Self, DomainError> {
        if (0.3..=400.0).contains(&value) {
            Ok(Weight(value))
        } else {
            Err(DomainError::WeightOutOfRange(value))
        }
    }

    pub fn kg(self) -> f32 {
        self.0
    }
}

/// Measurements taken at triage.
#[derive(Debug, Clone, PartialEq)]
pub struct Vitals {
    pub temperature: Temperature,
    pub blood_pressure: BloodPressure,
    pub pulse: Pulse,
    pub weight: Weight,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blood_pressure_rejects_swapped_numbers() {
        assert!(BloodPressure::new(120, 80).is_ok());
        assert!(BloodPressure::new(80, 120).is_err());
        assert!(BloodPressure::new(80, 80).is_err());
    }

    #[test]
    fn weight_rejects_zero() {
        assert!(Weight::from_kg(0.0).is_err());
        assert!(Weight::from_kg(3.2).is_ok());
    }

    #[test]
    fn temperature_accepts_the_limits() {
        assert!(Temperature::from_celsius(30.0).is_ok());
        assert!(Temperature::from_celsius(45.0).is_ok());
    }

    #[test]
    fn temperature_rejects_a_missing_decimal_point() {
        assert!(Temperature::from_celsius(372.0).is_err());
    }

    #[test]
    fn temperature_rejects_nan() {
        assert!(Temperature::from_celsius(f32::NAN).is_err());
    }

    #[test]
    fn pulse_checks_both_ends() {
        assert!(Pulse::from_bpm(19).is_err());
        assert!(Pulse::from_bpm(20).is_ok());
        assert!(Pulse::from_bpm(250).is_ok());
        assert!(Pulse::from_bpm(251).is_err());
    }
}
