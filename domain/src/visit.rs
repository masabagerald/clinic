use std::mem;

use chrono::{DateTime, Utc};

use crate::error::DomainError;
use crate::patient::ClinicNumber;
use crate::staff::{Action, Role};
use crate::vitals::Vitals;

/// Identifies a visit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VisitId(pub u64);

/// Identifies a member of staff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StaffId(pub u32);

/// Who is seeing the patient, and since when.
#[derive(Debug, Clone, PartialEq)]
pub struct Consultation {
    pub doctor: StaffId,
    pub started_at: DateTime<Utc>,
}

/// The doctor's findings and what the visit costs.
#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub diagnosis: String,
    pub charges_ugx: u64,
}

/// The payment that completed the visit.
#[derive(Debug, Clone, PartialEq)]
pub struct Payment {
    pub amount_ugx: u64,
    pub paid_at: DateTime<Utc>,
}

/// Where a visit is in the clinic. Each stage holds exactly the data gathered so far.
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    Registered,
    Triaged(Vitals),
    InConsultation(Vitals, Consultation),
    AwaitingPayment(Vitals, Consultation, Assessment),
    Completed(Vitals, Consultation, Assessment, Payment),
    Cancelled { reason: String },
}

impl Stage {
    /// A short name for messages.
    pub fn name(&self) -> &'static str {
        match self {
            Stage::Registered => "registered",
            Stage::Triaged(..) => "triaged",
            Stage::InConsultation(..) => "in consultation",
            Stage::AwaitingPayment(..) => "awaiting payment",
            Stage::Completed(..) => "completed",
            Stage::Cancelled { .. } => "cancelled",
        }
    }
}

/// One patient's trip through the clinic.
#[derive(Debug, Clone, PartialEq)]
pub struct Visit {
    id: VisitId,
    patient: ClinicNumber,
    reason: String,
    opened_at: DateTime<Utc>,
    stage: Stage,
}

impl Visit {
    /// Open a new visit at reception.
    pub fn open(
        by: Role,
        id: VisitId,
        patient: ClinicNumber,
        reason: &str,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        by.require(Action::OpenVisit)?;
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(DomainError::EmptyReason);
        }
        Ok(Visit {
            id,
            patient,
            reason: reason.to_string(),
            opened_at: now,
            stage: Stage::Registered,
        })
    }

    pub fn id(&self) -> VisitId {
        self.id
    }

    pub fn patient(&self) -> &ClinicNumber {
        &self.patient
    }

    pub fn reason(&self) -> &str {
        &self.reason
    }

    pub fn opened_at(&self) -> DateTime<Utc> {
        self.opened_at
    }

    pub fn stage(&self) -> &Stage {
        &self.stage
    }

    /// Nurse: record vitals. Only from Registered.
    pub fn triage(&mut self, by: Role, vitals: Vitals) -> Result<(), DomainError> {
        by.require(Action::RecordVitals)?;
        match self.stage {
            Stage::Registered => {
                self.stage = Stage::Triaged(vitals);
                Ok(())
            }
            _ => Err(self.invalid("triage")),
        }
    }

    /// Doctor: start seeing the patient. Only from Triaged.
    pub fn start_consultation(
        &mut self,
        by: Role,
        doctor: StaffId,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        by.require(Action::StartConsultation)?;
        match mem::replace(&mut self.stage, Stage::Registered) {
            Stage::Triaged(vitals) => {
                let consultation = Consultation {
                    doctor,
                    started_at: now,
                };
                self.stage = Stage::InConsultation(vitals, consultation);
                Ok(())
            }
            other => {
                self.stage = other;
                Err(self.invalid("start consultation"))
            }
        }
    }

    /// Doctor: record the diagnosis and charges. Only from InConsultation.
    pub fn record_assessment(
        &mut self,
        by: Role,
        diagnosis: &str,
        charges_ugx: u64,
    ) -> Result<(), DomainError> {
        by.require(Action::RecordAssessment)?;
        let diagnosis = diagnosis.trim();
        if diagnosis.is_empty() {
            return Err(DomainError::EmptyDiagnosis);
        }
        match mem::replace(&mut self.stage, Stage::Registered) {
            Stage::InConsultation(vitals, consultation) => {
                let assessment = Assessment {
                    diagnosis: diagnosis.to_string(),
                    charges_ugx,
                };
                self.stage = Stage::AwaitingPayment(vitals, consultation, assessment);
                Ok(())
            }
            other => {
                self.stage = other;
                Err(self.invalid("record assessment"))
            }
        }
    }

    /// Cashier: record payment, which completes the visit. Only from AwaitingPayment,
    /// and only for the exact amount charged.
    pub fn record_payment(
        &mut self,
        by: Role,
        amount_ugx: u64,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        by.require(Action::RecordPayment)?;
        match mem::replace(&mut self.stage, Stage::Registered) {
            Stage::AwaitingPayment(vitals, consultation, assessment) => {
                if amount_ugx != assessment.charges_ugx {
                    let due = assessment.charges_ugx;
                    self.stage = Stage::AwaitingPayment(vitals, consultation, assessment);
                    return Err(DomainError::PaymentMismatch {
                        paid: amount_ugx,
                        due,
                    });
                }
                let payment = Payment {
                    amount_ugx,
                    paid_at: now,
                };
                self.stage = Stage::Completed(vitals, consultation, assessment, payment);
                Ok(())
            }
            other => {
                self.stage = other;
                Err(self.invalid("record payment"))
            }
        }
    }

    /// Reception: cancel the visit. Only before the consultation starts.
    pub fn cancel(&mut self, by: Role, reason: &str) -> Result<(), DomainError> {
        by.require(Action::CancelVisit)?;
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(DomainError::EmptyCancellationReason);
        }
        match self.stage {
            Stage::Registered | Stage::Triaged(_) => {
                self.stage = Stage::Cancelled {
                    reason: reason.to_string(),
                };
                Ok(())
            }
            _ => Err(self.invalid("cancel")),
        }
    }

    /// The error for an action that isn't allowed in the current stage.
    fn invalid(&self, action: &'static str) -> DomainError {
        DomainError::InvalidVisitTransition {
            visit: self.id,
            stage: self.stage.name(),
            action,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vitals::{BloodPressure, Pulse, Temperature, Weight};

    fn now() -> DateTime<Utc> {
        "2026-12-24T09:00:00Z".parse().unwrap()
    }

    fn later() -> DateTime<Utc> {
        "2026-12-24T09:45:00Z".parse().unwrap()
    }

    fn vitals() -> Vitals {
        Vitals {
            temperature: Temperature::from_celsius(37.2).unwrap(),
            blood_pressure: BloodPressure::new(120, 80).unwrap(),
            pulse: Pulse::from_bpm(72).unwrap(),
            weight: Weight::from_kg(64.5).unwrap(),
        }
    }

    fn visit() -> Visit {
        Visit::open(
            Role::Receptionist,
            VisitId(1),
            ClinicNumber::from_sequence(1),
            "Headache",
            now(),
        )
        .unwrap()
    }

    /// A visit that has reached AwaitingPayment, charged 15,000 UGX.
    fn visit_awaiting_payment() -> Visit {
        let mut v = visit();
        v.triage(Role::Nurse, vitals()).unwrap();
        v.start_consultation(Role::Doctor, StaffId(7), now())
            .unwrap();
        v.record_assessment(Role::Doctor, "Tension headache", 15_000)
            .unwrap();
        v
    }

    #[test]
    fn open_trims_the_reason_and_rejects_an_empty_one() {
        let v = Visit::open(
            Role::Receptionist,
            VisitId(1),
            ClinicNumber::from_sequence(1),
            " Cough ",
            now(),
        )
        .unwrap();
        assert_eq!(v.reason(), "Cough");
        assert_eq!(v.stage(), &Stage::Registered);

        let blank = Visit::open(
            Role::Receptionist,
            VisitId(1),
            ClinicNumber::from_sequence(1),
            "  ",
            now(),
        );
        assert_eq!(blank, Err(DomainError::EmptyReason));
    }

    #[test]
    fn full_visit_reaches_completed() {
        let mut v = visit_awaiting_payment();
        v.record_payment(Role::Cashier, 15_000, later()).unwrap();
        match v.stage() {
            Stage::Completed(kept_vitals, consultation, assessment, payment) => {
                assert_eq!(kept_vitals, &vitals());
                assert_eq!(consultation.doctor, StaffId(7));
                assert_eq!(assessment.diagnosis, "Tension headache");
                assert_eq!(payment.paid_at, later());
            }
            other => panic!("expected completed, got {}", other.name()),
        }
    }

    #[test]
    fn consultation_needs_triage_first() {
        let mut v = visit();
        assert_eq!(
            v.start_consultation(Role::Doctor, StaffId(7), now()),
            Err(DomainError::InvalidVisitTransition {
                visit: VisitId(1),
                stage: "registered",
                action: "start consultation",
            })
        );
    }

    #[test]
    fn failed_transition_leaves_stage_unchanged() {
        let mut v = visit_awaiting_payment();
        let before = v.clone();
        assert!(
            v.start_consultation(Role::Doctor, StaffId(8), later())
                .is_err()
        );
        assert!(v.record_assessment(Role::Doctor, "Flu", 5_000).is_err());
        assert_eq!(v, before);
    }

    #[test]
    fn wrong_payment_is_rejected_and_changes_nothing() {
        let mut v = visit_awaiting_payment();
        let before = v.clone();
        assert_eq!(
            v.record_payment(Role::Cashier, 10_000, later()),
            Err(DomainError::PaymentMismatch {
                paid: 10_000,
                due: 15_000,
            })
        );
        assert_eq!(v, before);
    }

    #[test]
    fn empty_diagnosis_is_rejected() {
        let mut v = visit();
        v.triage(Role::Nurse, vitals()).unwrap();
        v.start_consultation(Role::Doctor, StaffId(7), now())
            .unwrap();
        assert_eq!(
            v.record_assessment(Role::Doctor, "  ", 15_000),
            Err(DomainError::EmptyDiagnosis)
        );
        assert_eq!(v.stage().name(), "in consultation");
    }

    #[test]
    fn cancel_works_before_consultation() {
        let mut v = visit();
        v.triage(Role::Nurse, vitals()).unwrap();
        v.cancel(Role::Receptionist, "Patient left").unwrap();
        assert_eq!(v.stage().name(), "cancelled");
    }

    #[test]
    fn cancel_is_refused_once_consultation_has_started() {
        let mut v = visit_awaiting_payment();
        assert!(v.cancel(Role::Receptionist, "Patient left").is_err());
        assert_eq!(v.stage().name(), "awaiting payment");
    }

    #[test]
    fn only_a_cashier_can_record_payment() {
        let mut v = visit_awaiting_payment();
        let before = v.clone();
        assert_eq!(
            v.record_payment(Role::Nurse, 15_000, later()),
            Err(DomainError::NotAllowed {
                role: Role::Nurse,
                action: Action::RecordPayment,
            })
        );
        assert_eq!(v, before);
    }

    /// The error for `role` trying to do `action`.
    fn not_allowed(role: Role, action: Action) -> Result<(), DomainError> {
        Err(DomainError::NotAllowed { role, action })
    }

    #[test]
    fn only_a_receptionist_can_open_a_visit() {
        let result = Visit::open(
            Role::Cashier,
            VisitId(1),
            ClinicNumber::from_sequence(1),
            "Cough",
            now(),
        );
        assert_eq!(
            result.map(|_| ()),
            not_allowed(Role::Cashier, Action::OpenVisit)
        );
    }

    #[test]
    fn only_a_nurse_can_triage() {
        let mut v = visit();
        assert_eq!(
            v.triage(Role::Cashier, vitals()),
            not_allowed(Role::Cashier, Action::RecordVitals)
        );
        assert_eq!(v.stage(), &Stage::Registered);
    }

    #[test]
    fn only_a_doctor_can_start_a_consultation() {
        let mut v = visit();
        v.triage(Role::Nurse, vitals()).unwrap();
        assert_eq!(
            v.start_consultation(Role::Nurse, StaffId(7), now()),
            not_allowed(Role::Nurse, Action::StartConsultation)
        );
        assert_eq!(v.stage().name(), "triaged");
    }

    #[test]
    fn only_a_doctor_can_record_an_assessment() {
        let mut v = visit();
        v.triage(Role::Nurse, vitals()).unwrap();
        v.start_consultation(Role::Doctor, StaffId(7), now())
            .unwrap();
        assert_eq!(
            v.record_assessment(Role::Nurse, "Flu", 5_000),
            not_allowed(Role::Nurse, Action::RecordAssessment)
        );
        assert_eq!(v.stage().name(), "in consultation");
    }

    #[test]
    fn only_a_receptionist_can_cancel() {
        let mut v = visit();
        assert_eq!(
            v.cancel(Role::Doctor, "Patient left"),
            not_allowed(Role::Doctor, Action::CancelVisit)
        );
        assert_eq!(v.stage(), &Stage::Registered);
    }
}
