//! Port of packages/contracts/src/provider.ts.

use crate::base::{IsoDateTime, ProviderThreadId, ThreadId, TrimmedMax, TrimmedNonEmpty};
use crate::chat_attachment::{get_provider_attachment_limit_error, ChatAttachment, PROVIDER_SEND_TURN_MAX_INPUT_CHARS};
use crate::compat::ErrorTag;
use crate::model_selection::ModelSelection;
use crate::provider_policy::ProviderInteractionMode;
use crate::provider_setup::SignInUrl;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

pub type McpServerName = TrimmedMax<256>;

fn de_attachments<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<ChatAttachment>>, D::Error> {
    let v = Vec::<ChatAttachment>::deserialize(d)?;
    match get_provider_attachment_limit_error(&v) {
        Some(e) => Err(D::Error::custom(e)),
        None => Ok(Some(v)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSendTurnInput {
    pub thread_id: ThreadId,
    /// Internal recovery: permits empty turns only for adapters supporting promptless continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuation: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<TrimmedMax<PROVIDER_SEND_TURN_MAX_INPUT_CHARS>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "de_attachments")]
    pub attachments: Option<Vec<ChatAttachment>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_selection: Option<ModelSelection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interaction_mode: Option<ProviderInteractionMode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUploadFeedbackInput {
    pub thread_id: ThreadId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<TrimmedNonEmpty>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUploadFeedbackResult { pub feedback_id: TrimmedNonEmpty }

/// One of an agent's MCP servers, in the thread whose session asked for a sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderMcpSignInStartInput {
    pub thread_id: ThreadId,
    pub provider_thread_id: ProviderThreadId,
    pub server: McpServerName,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderMcpSignInStartResult {
    /// The page to approve the sign-in on; null when the server needs none any more.
    pub authorization_url: Option<SignInUrl>,
    /// The environment's time when it found the server already signed in.
    pub signed_in_at: Option<IsoDateTime>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderMcpSignInCompleteInput {
    pub thread_id: ThreadId,
    pub provider_thread_id: ProviderThreadId,
    pub server: McpServerName,
    /// The address the browser was sent to after approving, usually a localhost page.
    pub callback_url: TrimmedMax<16_384>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderMcpSignInCompleteResult {
    /// The environment's time, so a later notice that needs a sign-in again offers one.
    pub signed_in_at: IsoDateTime,
}

/// Safe to show: never carries the callback URL, codes or tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderMcpSignInError { pub server: String, pub detail: String }
impl ErrorTag for ProviderMcpSignInError { const TAG: &'static str = "ProviderMcpSignInError"; }

/// Why the gateway can't serve a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum McpGatewayUnavailableReason { TurnedOff, LabsOff, RunsLocally, InsecureAddress }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum McpGatewaySignIn { SignedIn, SignedOut, NoSignIn, Unreachable }

/// One configured server as the gateway sees it. Never carries a secret, token or header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpGatewayServer {
    pub name: McpServerName,
    /// Its URL or command line, never a secret.
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<McpGatewayUnavailableReason>,
    /// Its icon as a small data URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub sign_in: McpGatewaySignIn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpGatewayServers { pub enabled: bool, pub servers: Vec<McpGatewayServer> }

/// Each configured server's icon by name, for its tools in a transcript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServerIcons { pub icons: BTreeMap<McpServerName, String> }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpGatewayServerInput { pub server: McpServerName }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpGatewaySignInStartResult { pub authorization_url: SignInUrl }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpGatewaySignInCompleteInput { pub server: McpServerName, pub callback_url: TrimmedMax<16_384> }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUploadFeedbackError {
    pub thread_id: ThreadId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<serde_json::Value>,
}
impl ErrorTag for ProviderUploadFeedbackError { const TAG: &'static str = "ProviderUploadFeedbackError"; }

impl ProviderUploadFeedbackError {
    pub fn message(&self) -> String {
        format!("Failed to upload feedback for thread {}.", self.thread_id.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compat::TaggedError;
    use serde_json::json;

    #[test]
    fn send_turn() {
        let t: ProviderSendTurnInput = serde_json::from_value(json!({
            "threadId":"t","input":" hi ","modelSelection":{"provider":"codex","model":"m"},"interactionMode":"plan"
        })).unwrap();
        assert_eq!(t.input.unwrap().as_str(), "hi");
        assert!(serde_json::from_value::<ProviderSendTurnInput>(json!({"threadId":"t","input":"   "})).is_err());
    }

    #[test]
    fn errors_carry_tag() {
        let v = serde_json::to_value(TaggedError(ProviderMcpSignInError { server: "s".into(), detail: "d".into() })).unwrap();
        assert_eq!(v["_tag"], "ProviderMcpSignInError");
    }
}
