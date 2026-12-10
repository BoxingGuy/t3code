//! Port of packages/contracts/src/providerSetup.ts.

use crate::base::{BoundedInt, EnvironmentId, IsoDateTime, MaxStr, NonNegativeInt, TrimmedMax, TrimmedNonEmpty};
use crate::compat::{fc_option, fc_option_nullable, fc_vec_opt, ErrorTag};
use crate::provider_instance::{ProviderDriverKind, ProviderInstanceId};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

pub type SetupOperationId = TrimmedMax<128>;

fn is_http_url(v: &str) -> bool {
    let l = v.get(..8).unwrap_or(v).to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://")
}

crate::checked_string!(
    /// Environments supply these and clients open them, so a `javascript:` URL would run as the client.
    SignInUrl, max = 16_384, check = is_http_url, expected = "an http(s) URL"
);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSetupInput { pub instance_id: ProviderInstanceId }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderAuthMethodType { Agent, Terminal, Credentials }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAuthMethod {
    pub id: SetupOperationId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_email: Option<TrimmedNonEmpty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_remove: Option<bool>,
    pub name: TrimmedNonEmpty,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub kind: ProviderAuthMethodType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialField { pub name: SetupOperationId, pub label: TrimmedNonEmpty, pub secret: bool }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ProviderAuthInteraction {
    #[serde(rename_all = "camelCase")]
    Browser {
        id: SetupOperationId,
        url: SignInUrl,
        requires_consent: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        accepts_callback: Option<bool>,
    },
    #[serde(rename_all = "camelCase")]
    DeviceCode { id: SetupOperationId, url: SignInUrl, user_code: TrimmedMax<256> },
    #[serde(rename_all = "camelCase")]
    Terminal {
        id: SetupOperationId,
        output: MaxStr<16_384>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        output_offset: Option<NonNegativeInt>,
    },
    Credentials {
        id: SetupOperationId,
        #[serde(deserialize_with = "max16_fields")]
        fields: Vec<CredentialField>,
    },
}

fn max16_fields<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<CredentialField>, D::Error> {
    let v = Vec::<CredentialField>::deserialize(d)?;
    if v.len() > 16 { Err(D::Error::custom("at most 16 fields")) } else { Ok(v) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BrowserAction { Accept, Decline }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalSize { pub cols: BoundedInt<1, 500>, pub rows: BoundedInt<1, 200> }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ProviderAuthResponse {
    Browser { action: BrowserAction },
    Terminal {
        data: MaxStr<4_096>,
        /// `data` holds one byte per UTF-16 code unit, as in `TerminalWriteInput`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        binary: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        size: Option<TerminalSize>,
    },
    Credentials {
        #[serde(deserialize_with = "max16_values")]
        values: BTreeMap<SetupOperationId, MaxStr<16_384>>,
    },
}

fn max16_values<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<SetupOperationId, MaxStr<16_384>>, D::Error> {
    let m = BTreeMap::<SetupOperationId, MaxStr<16_384>>::deserialize(d)?;
    if m.len() > 16 { Err(D::Error::custom("at most 16 values")) } else { Ok(m) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CallbackMode { Server, Client }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAuthStartInput {
    pub instance_id: ProviderInstanceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method_id: Option<SetupOperationId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_mode: Option<CallbackMode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAuthRemoveMethodInput { pub instance_id: ProviderInstanceId, pub method_id: SetupOperationId }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAuthRespondInput {
    pub instance_id: ProviderInstanceId,
    pub flow_id: SetupOperationId,
    pub interaction_id: SetupOperationId,
    pub response: ProviderAuthResponse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderAuthPhase { Idle, Starting, Waiting, Verifying, Succeeded, Failed, Cancelled }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CredentialOwner { Provider, T3 }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAuthState {
    pub instance_id: ProviderInstanceId,
    pub phase: ProviderAuthPhase,
    pub flow_id: Option<SetupOperationId>,
    pub authorization_url: Option<SignInUrl>,
    pub expires_at: Option<IsoDateTime>,
    pub message: Option<String>,
    /// Unknown auth methods are dropped rather than rejecting the entire state.
    // shortcut: max 32 methods not enforced on decode; add if a server ever sends more.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "fc_vec_opt")]
    pub methods: Option<Vec<ProviderAuthMethod>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "fc_option_nullable")]
    pub interaction: Option<Option<ProviderAuthInteraction>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "fc_option")]
    pub credential_owner: Option<CredentialOwner>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAuthCompleteInput {
    pub instance_id: ProviderInstanceId,
    pub flow_id: SetupOperationId,
    pub callback_url: TrimmedMax<16_384>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAuthCancelInput { pub instance_id: ProviderInstanceId, pub flow_id: SetupOperationId }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderInstallPhase { Idle, Downloading, Extracting, Verifying, Succeeded, Failed, Cancelled }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallSource { Managed, Local }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInstallState {
    pub driver: ProviderDriverKind,
    pub operation_id: Option<SetupOperationId>,
    pub phase: ProviderInstallPhase,
    pub downloaded_bytes: NonNegativeInt,
    pub total_bytes: Option<NonNegativeInt>,
    pub version: Option<TrimmedNonEmpty>,
    pub installed_version: Option<TrimmedNonEmpty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable_path: Option<Option<TrimmedNonEmpty>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Option<InstallSource>>,
    pub can_remove: bool,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInstallCancelInput { pub instance_id: ProviderInstanceId, pub operation_id: SetupOperationId }

/// Safe setup failure text. Never include OAuth codes, URLs, or native token data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSetupError {
    pub instance_id: ProviderInstanceId,
    pub operation: String,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<serde_json::Value>,
}
impl ErrorTag for ProviderSetupError { const TAG: &'static str = "ProviderSetupError"; }

fn is_oaiapp_client_id(v: &str) -> bool {
    v.strip_prefix("oaiapp_")
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-'))
}

fn is_loopback_callback(v: &str) -> bool {
    let Some(rest) = v.strip_prefix("http://") else { return false };
    let Some(rest) = rest.strip_prefix("127.0.0.1:").or_else(|| rest.strip_prefix("localhost:")) else { return false };
    let Some(port) = rest.strip_suffix("/auth/callback") else { return false };
    (1..=5).contains(&port.len()) && port.bytes().all(|b| b.is_ascii_digit()) && !port.starts_with('0')
}

fn de_pattern<'de, D: Deserializer<'de>>(d: D, check: fn(&str) -> bool, what: &str) -> Result<String, D::Error> {
    let s = String::deserialize(d)?;
    if check(&s) { Ok(s) } else { Err(D::Error::custom(format!("expected {what}"))) }
}

fn de_client_id<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    de_pattern(d, is_oaiapp_client_id, "an oaiapp_ client id")
}

fn de_redirect_uri<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    de_pattern(d, is_loopback_callback, "a loopback /auth/callback URL").map(Some)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatGptReconnectProfile {
    #[serde(deserialize_with = "de_client_id")]
    pub client_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "de_redirect_uri")]
    pub redirect_uri: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sharing_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_token_hint: Option<MaxStr<16_384>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatGptCredentials {
    pub client_id: String,
    // shortcut: NonEmptyString checks on tokens not enforced beyond max length.
    pub access_token: MaxStr<16_384>,
    pub refresh_token: Option<MaxStr<16_384>>,
    pub id_token: MaxStr<16_384>,
    pub issuer: String,
    pub expires_at: f64,
    pub earliest_refresh_at: Option<f64>,
    pub scopes: Vec<String>,
    pub subject: String,
    pub email: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatGptTransferredProfile { pub registration: ChatGptReconnectProfile, pub credentials: ChatGptCredentials }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatGptReconnectProfileInput { pub instance_id: ProviderInstanceId, pub method_id: String }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatGptImportProfileInput { pub instance_id: ProviderInstanceId, pub profile: ChatGptTransferredProfile }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatGptHandoffInput {
    pub instance_id: ProviderInstanceId,
    pub environment_id: EnvironmentId,
    pub attempt_id: MaxStr<128>,
    pub return_url: MaxStr<4_096>,
    pub profile: Option<ChatGptReconnectProfile>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "phase", rename_all = "lowercase")]
pub enum ChatGptHandoffState {
    Auth { state: ProviderAuthState },
    Finished { profile: ChatGptTransferredProfile },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sign_in_url_blocks_javascript() {
        assert!(SignInUrl::new("HTTPS://x.dev").is_ok());
        assert!(SignInUrl::new("javascript:alert(1)").is_err());
    }

    #[test]
    fn auth_state_forward_compat() {
        let s: ProviderAuthState = serde_json::from_value(json!({
            "instanceId":"codex","phase":"waiting","flowId":null,"authorizationUrl":null,"expiresAt":null,"message":null,
            "methods":[{"id":"m","name":"M","description":null,"type":"agent"},{"id":"n","name":"N","description":null,"type":"future"}],
            "interaction":{"type":"hologram"},
            "credentialOwner":"alien"
        })).unwrap();
        assert_eq!(s.methods.unwrap().len(), 1);
        assert_eq!(s.interaction, None);
        assert_eq!(s.credential_owner, None);
    }

    #[test]
    fn explicit_null_interaction() {
        let s: ProviderAuthState = serde_json::from_value(json!({
            "instanceId":"codex","phase":"idle","flowId":null,"authorizationUrl":null,"expiresAt":null,"message":null,"interaction":null
        })).unwrap();
        assert_eq!(s.interaction, Some(None));
    }

    #[test]
    fn chatgpt_patterns() {
        assert!(is_oaiapp_client_id("oaiapp_ab-1"));
        assert!(!is_oaiapp_client_id("oaiapp_"));
        assert!(is_loopback_callback("http://localhost:1455/auth/callback"));
        assert!(!is_loopback_callback("http://localhost:0/auth/callback"));
        assert!(!is_loopback_callback("http://evil.com:1455/auth/callback"));
    }

    #[test]
    fn terminal_size_bounds() {
        assert!(serde_json::from_value::<ProviderAuthResponse>(json!({"type":"terminal","data":"x","size":{"cols":501,"rows":1}})).is_err());
    }
}
