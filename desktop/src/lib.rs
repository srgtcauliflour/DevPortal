//! Platform-neutral domain primitives for DevPortal.
//! This crate intentionally has no UI, network client, credential store, or
//! cryptographic implementation yet. Those boundaries will be added behind
//! explicit interfaces and tested independently.

use std::fmt;

/// Unique identifier for one user-approved desktop handoff task.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct TaskId(String);

impl TaskId {
    /// Construct a task identifier after validating its wire-safe form.
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 128
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        {
            return Err(ValidationError::InvalidTaskId);
        }
        Ok(Self(value))
    }

    /// Return the opaque identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Origin of the private key used to create a P12 identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyOrigin {
    IphoneSoftwareKey,
    DesktopSoftwareKey,
}

/// Explicit P12 task lifecycle. Transfer alone can never mark a task complete.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum P12TaskState {
    Created,
    AwaitingUserApproval,
    KeyMaterialAuthorised,
    CertificateAvailable,
    Packaging,
    OutputReady,
    ReturningToIphone,
    ValidatingOnIphone,
    Completed,
    Cancelled,
    Failed,
}

impl P12TaskState {
    /// Check whether a requested state transition is legal.
    pub fn transition(self, next: Self) -> Result<Self, StateTransitionError> {
        use P12TaskState::*;
        let allowed = matches!(
            (self, next),
            (Created, AwaitingUserApproval)
                | (AwaitingUserApproval, KeyMaterialAuthorised)
                | (KeyMaterialAuthorised, CertificateAvailable)
                | (CertificateAvailable, Packaging)
                | (Packaging, OutputReady)
                | (OutputReady, ReturningToIphone)
                | (ReturningToIphone, ValidatingOnIphone)
                | (ValidatingOnIphone, Completed)
                | (Created, Cancelled)
                | (AwaitingUserApproval, Cancelled)
                | (KeyMaterialAuthorised, Cancelled)
                | (CertificateAvailable, Cancelled)
                | (Packaging, Cancelled)
                | (OutputReady, Cancelled)
                | (ReturningToIphone, Cancelled)
                | (ValidatingOnIphone, Cancelled)
                | (Created, Failed)
                | (AwaitingUserApproval, Failed)
                | (KeyMaterialAuthorised, Failed)
                | (CertificateAvailable, Failed)
                | (Packaging, Failed)
                | (OutputReady, Failed)
                | (ReturningToIphone, Failed)
                | (ValidatingOnIphone, Failed)
        );
        if allowed {
            Ok(next)
        } else {
            Err(StateTransitionError {
                from: self,
                to: next,
            })
        }
    }

    /// Whether the task has reached a terminal state.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled | Self::Failed)
    }
}

/// Non-secret metadata describing the expected P12 output.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct P12OutputExpectation {
    pub certificate_sha256: String,
    pub maximum_bytes: u64,
    pub expected_key_origin: KeyOrigin,
}

impl P12OutputExpectation {
    /// Validate fingerprint syntax and transfer size limit.
    pub fn validate(&self) -> Result<(), ValidationError> {
        let bytes = self.certificate_sha256.as_bytes();
        if bytes.len() != 64 || !bytes.iter().all(u8::is_ascii_hexdigit) {
            return Err(ValidationError::InvalidSha256Fingerprint);
        }
        if self.maximum_bytes == 0 {
            return Err(ValidationError::InvalidMaximumSize);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValidationError {
    InvalidTaskId,
    InvalidSha256Fingerprint,
    InvalidMaximumSize,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ValidationError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateTransitionError {
    pub from: P12TaskState,
    pub to: P12TaskState,
}

impl fmt::Display for StateTransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid P12 task transition: {:?} -> {:?}",
            self.from, self.to
        )
    }
}

impl std::error::Error for StateTransitionError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_id_accepts_safe_values() {
        assert_eq!(TaskId::new("task_01-abc").unwrap().as_str(), "task_01-abc");
    }

    #[test]
    fn task_id_rejects_path_and_control_characters() {
        assert_eq!(
            TaskId::new("../secret"),
            Err(ValidationError::InvalidTaskId)
        );
        assert_eq!(TaskId::new("task\n1"), Err(ValidationError::InvalidTaskId));
    }

    #[test]
    fn task_must_be_validated_before_completion() {
        let path = [
            P12TaskState::AwaitingUserApproval,
            P12TaskState::KeyMaterialAuthorised,
            P12TaskState::CertificateAvailable,
            P12TaskState::Packaging,
            P12TaskState::OutputReady,
            P12TaskState::ReturningToIphone,
            P12TaskState::ValidatingOnIphone,
            P12TaskState::Completed,
        ];
        let mut state = P12TaskState::Created;
        for next in path {
            state = state.transition(next).unwrap();
        }
        assert_eq!(state, P12TaskState::Completed);
    }

    #[test]
    fn transfer_cannot_skip_iphone_validation() {
        assert!(P12TaskState::OutputReady
            .transition(P12TaskState::Completed)
            .is_err());
    }

    #[test]
    fn terminal_tasks_cannot_resume() {
        assert!(P12TaskState::Completed.is_terminal());
        assert!(P12TaskState::Cancelled.is_terminal());
        assert!(P12TaskState::Failed.is_terminal());
        assert!(P12TaskState::Completed
            .transition(P12TaskState::Packaging)
            .is_err());
    }

    #[test]
    fn output_expectation_checks_fingerprint_and_size() {
        let good = P12OutputExpectation {
            certificate_sha256: "a".repeat(64),
            maximum_bytes: 8 * 1024 * 1024,
            expected_key_origin: KeyOrigin::IphoneSoftwareKey,
        };
        assert!(good.validate().is_ok());
        let bad = P12OutputExpectation {
            certificate_sha256: "invalid".into(),
            maximum_bytes: 100,
            expected_key_origin: KeyOrigin::DesktopSoftwareKey,
        };
        assert_eq!(
            bad.validate(),
            Err(ValidationError::InvalidSha256Fingerprint)
        );
    }
}
