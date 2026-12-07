//! The prompt a background job's credential request opens (see
//! `app::credential_requests`): one masked field for a password or a key
//! passphrase, or the buttons of a trust question (certificate, host key).

use crate::app::text_input::TextField;
use crate::credential_prompt::{HostKeyAnswer, SecretKind};

#[derive(Debug, Clone)]
pub struct CredentialPrompt {
    /// The request this prompt answers.
    pub id: u64,
    pub kind: SecretKind,
    /// `user@host` or the key file.
    pub subject: String,
    /// The previous answer was wrong.
    pub retry: bool,
    pub input: TextField,
    /// The focused button of a host key question.
    pub button: HostKeyButton,
}

/// The buttons of the unknown host key question, left to right. Rejecting
/// is focused first, so Enter alone never trusts a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HostKeyButton {
    AcceptOnce,
    AcceptAndSave,
    #[default]
    Reject,
}

impl HostKeyButton {
    pub const ALL: [Self; 3] = [Self::AcceptOnce, Self::AcceptAndSave, Self::Reject];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The button left (`step` -1) or right (+1) of this one, stopping at
    /// the ends.
    pub fn moved(self, step: isize) -> Self {
        let last = Self::ALL.len() - 1;
        Self::ALL[self.index().saturating_add_signed(step).min(last)]
    }

    /// What pressing it answers (`None`: refused).
    pub fn answer(self) -> Option<HostKeyAnswer> {
        match self {
            Self::AcceptOnce => Some(HostKeyAnswer::Once),
            Self::AcceptAndSave => Some(HostKeyAnswer::Save),
            Self::Reject => None,
        }
    }
}
