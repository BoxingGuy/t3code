//! Port of packages/contracts/src/providerPolicy.ts.

use crate::base::TrimmedNonEmpty;
use crate::chat_attachment::{ChatImageOrFileAttachment, PROVIDER_SEND_TURN_MAX_ATTACHMENTS};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderApprovalPolicy { Untrusted, OnFailure, OnRequest, Never }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderSandboxMode { ReadOnly, WorkspaceWrite, DangerFullAccess }

/// Ordered by how much the agent may do without asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuntimeMode { ApprovalRequired, AutoAcceptEdits, Auto, FullAccess }

pub const DEFAULT_RUNTIME_MODE: RuntimeMode = RuntimeMode::FullAccess;

/// Whether `mode` grants the agent more than `ceiling`; no ceiling allows every mode.
pub fn is_runtime_mode_above(mode: RuntimeMode, ceiling: Option<RuntimeMode>) -> bool {
    ceiling.is_some_and(|c| mode > c)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderInteractionMode { #[default] Default, Plan }

pub const DEFAULT_PROVIDER_INTERACTION_MODE: ProviderInteractionMode = ProviderInteractionMode::Default;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderRequestKind { Command, FileRead, FileChange, McpElicitation, Permission }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderApprovalDecision { Accept, AcceptForSession, AcceptAlways, Decline, Cancel }

/// Why an approval reached the user although the thread runs with full access.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderApprovalFullAccessOverride { AskRule, ProviderCheck }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderApprovalOption {
    pub decision: ProviderApprovalDecision,
    pub label: TrimmedNonEmpty,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<TrimmedNonEmpty>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushHookCommand { pub name: String, pub command: String }

/// What an approval to run a repository's push hooks names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderApprovalPushHooks {
    pub branch: String,
    /// Hook files, relative to the checkout when they are in it.
    pub files: Vec<String>,
    /// Hooks Git's configuration defines.
    pub commands: Vec<PushHookCommand>,
}

pub type ProviderUserInputAnswers = BTreeMap<String, serde_json::Value>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct UserInputAttachments(pub BTreeMap<String, Vec<ChatImageOrFileAttachment>>);

impl<'de> Deserialize<'de> for UserInputAttachments {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let m = BTreeMap::<String, Vec<ChatImageOrFileAttachment>>::deserialize(d)?;
        if m.values().any(|v| v.len() > PROVIDER_SEND_TURN_MAX_ATTACHMENTS) {
            return Err(D::Error::custom(format!("at most {PROVIDER_SEND_TURN_MAX_ATTACHMENTS} attachments per question")));
        }
        Ok(Self(m))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserInputAttachmentAnswerPayload {
    pub request_id: TrimmedNonEmpty,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question_text_by_id: Option<BTreeMap<String, String>>,
    pub answers: ProviderUserInputAnswers,
    pub attachments_by_question_id: UserInputAttachments,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_mode_ceiling() {
        assert!(is_runtime_mode_above(RuntimeMode::FullAccess, Some(RuntimeMode::Auto)));
        assert!(!is_runtime_mode_above(RuntimeMode::Auto, Some(RuntimeMode::Auto)));
        assert!(!is_runtime_mode_above(RuntimeMode::FullAccess, None));
        assert_eq!(serde_json::to_string(&RuntimeMode::AutoAcceptEdits).unwrap(), "\"auto-accept-edits\"");
        assert_eq!(serde_json::to_string(&ProviderApprovalDecision::AcceptForSession).unwrap(), "\"acceptForSession\"");
    }
}
