use crate::error::DomainError;

/// What a member of staff does at the clinic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Receptionist,
    Nurse,
    Doctor,
    Cashier,
    Admin,
}

/// Something a member of staff can try to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    RegisterPatient,
    OpenVisit,
    CancelVisit,
    RecordVitals,
    StartConsultation,
    RecordAssessment,
    RecordPayment,
    ManageStaff,
    ReadAuditLog,
}

impl Role {
    /// Is this role allowed to do `action`?
    pub fn can(self, action: Action) -> bool {
        match action {
            Action::RegisterPatient | Action::OpenVisit | Action::CancelVisit => {
                self == Role::Receptionist
            }
            Action::RecordVitals => self == Role::Nurse,
            Action::StartConsultation | Action::RecordAssessment => self == Role::Doctor,
            Action::RecordPayment => self == Role::Cashier,
            Action::ManageStaff | Action::ReadAuditLog => self == Role::Admin,
        }
    }

    /// Ok if this role may do `action`, otherwise a NotAllowed error.
    pub fn require(self, action: Action) -> Result<(), DomainError> {
        if self.can(action) {
            Ok(())
        } else {
            Err(DomainError::NotAllowed { role: self, action })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_role_can_do_its_own_job() {
        assert!(Role::Receptionist.can(Action::OpenVisit));
        assert!(Role::Nurse.can(Action::RecordVitals));
        assert!(Role::Doctor.can(Action::RecordAssessment));
        assert!(Role::Cashier.can(Action::RecordPayment));
        assert!(Role::Admin.can(Action::ReadAuditLog));
    }

    #[test]
    fn roles_cannot_do_each_others_jobs() {
        assert!(!Role::Nurse.can(Action::StartConsultation));
        assert!(!Role::Doctor.can(Action::RecordPayment));
        assert!(!Role::Admin.can(Action::RecordVitals));
    }
}
