//! Port of packages/contracts/src/baseSchemas.ts (primitives and branded IDs).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContractError {
    #[error("expected a non-blank string")]
    Blank,
    #[error("expected an integer in {min}..={max}, got {value}")]
    OutOfRange { value: i64, min: i64, max: i64 },
}

/// Trims Unicode whitespace at both edges, as `String.prototype.trim` does.
pub fn trim(value: &str) -> &str {
    value.trim()
}

/// Trims ASCII whitespace only. Git ref names keep Unicode whitespace.
pub fn trim_ascii_whitespace(value: &str) -> &str {
    value.trim_matches(|c: char| c == ' ' || ('\t'..='\r').contains(&c))
}

/// Port of `TrimmedNonEmptyString` and `makeEntityId`: trimmed, non-blank string.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TrimmedNonEmpty(String);

impl TrimmedNonEmpty {
    pub fn new(value: impl AsRef<str>) -> Result<Self, ContractError> {
        let trimmed = trim(value.as_ref());
        if trimmed.is_empty() {
            Err(ContractError::Blank)
        } else {
            Ok(Self(trimmed.to_owned()))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TrimmedNonEmpty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for TrimmedNonEmpty {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for TrimmedNonEmpty {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(d)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

/// Port of `NonBlankString`: keeps edge whitespace, rejects all-whitespace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct NonBlank(String);

impl NonBlank {
    pub fn new(value: impl Into<String>) -> Result<Self, ContractError> {
        let value = value.into();
        if value.trim().is_empty() {
            Err(ContractError::Blank)
        } else {
            Ok(Self(value))
        }
    }
}

impl<'de> Deserialize<'de> for NonBlank {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(d)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

/// Port of `GitRefName`: trims ASCII whitespace only, must be non-blank after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct GitRefName(String);

impl GitRefName {
    pub fn new(value: impl AsRef<str>) -> Result<Self, ContractError> {
        let trimmed = trim_ascii_whitespace(value.as_ref());
        if trimmed.is_empty() {
            Err(ContractError::Blank)
        } else {
            Ok(Self(trimmed.to_owned()))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for GitRefName {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(d)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

/// Port of `NonNegativeInt`, `PositiveInt`, `PortSchema` as one bounded type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct BoundedInt<const MIN: i64, const MAX: i64>(i64);

impl<const MIN: i64, const MAX: i64> BoundedInt<MIN, MAX> {
    pub fn new(value: i64) -> Result<Self, ContractError> {
        if (MIN..=MAX).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ContractError::OutOfRange { value, min: MIN, max: MAX })
        }
    }
    pub fn get(self) -> i64 {
        self.0
    }
}

impl<'de, const MIN: i64, const MAX: i64> Deserialize<'de> for BoundedInt<MIN, MAX> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = i64::deserialize(d)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

pub type NonNegativeInt = BoundedInt<0, { i64::MAX }>;
pub type PositiveInt = BoundedInt<1, { i64::MAX }>;
pub type Port = BoundedInt<1, 65535>;

/// Declares a branded ID type, matching `makeEntityId("ThreadId")` etc.
#[macro_export]
macro_rules! entity_id {
    ($($name:ident),* $(,)?) => {
        $(
            #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
            #[serde(transparent)]
            pub struct $name(pub $crate::base::TrimmedNonEmpty);
            impl $name {
                pub fn new(value: impl AsRef<str>) -> Result<Self, $crate::base::ContractError> {
                    Ok(Self($crate::base::TrimmedNonEmpty::new(value)?))
                }
            }
        )*
    };
}

entity_id!(
    ThreadId, ProjectId, EnvironmentId, CommandId, EventId, MessageId, TurnId, RunId,
    RunAttemptId, NodeId, GuestShareId, GuestMessageId, AuthSessionId, ProviderItemId,
    ProviderSessionId, ProviderThreadId, ProviderTurnId, TurnItemId, RuntimeRequestId,
    ScheduledTaskId, SecretRef, ApprovalRequestId, CheckpointRef, CheckpointId,
    CheckpointScopeId, ContextHandoffId, ContextTransferId, RawEventId, PlanId,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClientSurface { Web, Desktop, Mobile, Cli }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientOs {
    #[serde(rename = "macOS")] MacOs,
    Windows,
    Linux,
    #[serde(rename = "iOS")] Ios,
    Android,
    #[serde(rename = "ChromeOS")] ChromeOs,
    #[serde(rename = "other")] Other,
    #[serde(rename = "unknown")] Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClientDeviceType { Desktop, Phone, Tablet, Unknown }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClientWebDeployment { Hosted, Server }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClientConnectionMethod { Direct, Ssh, Relay, Unknown }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DpopFailureReason { TimeWindow, KeyMismatch, RequestMismatch, TokenMismatch, Replay, InvalidProof }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_rejects_blank_ids() {
        assert_eq!(ThreadId::new("  t1  ").unwrap().0.as_str(), "t1");
        assert_eq!(ThreadId::new("   "), Err(ContractError::Blank));
    }

    #[test]
    fn ids_deserialize_trimmed() {
        let id: ProjectId = serde_json::from_str("\" p \"").unwrap();
        assert_eq!(id.0.as_str(), "p");
        assert!(serde_json::from_str::<ProjectId>("\"  \"").is_err());
    }

    #[test]
    fn git_ref_keeps_unicode_whitespace() {
        let r = GitRefName::new("\u{3000}main\t").unwrap();
        assert_eq!(r.as_str(), "\u{3000}main");
        assert!(GitRefName::new(" \t ").is_err());
    }

    #[test]
    fn bounded_ints() {
        assert!(NonNegativeInt::new(0).is_ok());
        assert!(NonNegativeInt::new(-1).is_err());
        assert!(PositiveInt::new(0).is_err());
        assert!(Port::new(65535).is_ok());
        assert!(Port::new(65536).is_err());
    }

    #[test]
    fn client_enums_use_wire_names() {
        assert_eq!(serde_json::to_string(&ClientOs::MacOs).unwrap(), "\"macOS\"");
        assert_eq!(serde_json::to_string(&DpopFailureReason::TimeWindow).unwrap(), "\"time_window\"");
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct CheckError(pub &'static str);

/// Declares a trimmed, non-blank string with a max length (in UTF-16 units, like JS) and an extra check.
#[macro_export]
macro_rules! checked_string {
    ($(#[$m:meta])* $name:ident, max = $max:expr, check = $check:expr, expected = $exp:literal) => {
        $(#[$m])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
        #[serde(transparent)]
        pub struct $name(String);
        impl $name {
            pub fn new(value: impl AsRef<str>) -> Result<Self, $crate::base::CheckError> {
                let v = value.as_ref().trim();
                let check: fn(&str) -> bool = $check;
                if v.is_empty() || v.encode_utf16().count() > $max || !check(v) {
                    Err($crate::base::CheckError($exp))
                } else {
                    Ok(Self(v.to_owned()))
                }
            }
            pub fn as_str(&self) -> &str { &self.0 }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.0) }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let raw = String::deserialize(d)?;
                Self::new(raw).map_err(serde::de::Error::custom)
            }
        }
    };
}

/// `TrimmedNonEmptyString.check(isMaxLength(N))`. Length counts UTF-16 units, as JS does.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct TrimmedMax<const N: usize>(String);

impl<const N: usize> TrimmedMax<N> {
    pub fn new(value: impl AsRef<str>) -> Result<Self, CheckError> {
        let v = value.as_ref().trim();
        if v.is_empty() {
            Err(CheckError("a non-blank string"))
        } else if v.encode_utf16().count() > N {
            Err(CheckError("a string within its maximum length"))
        } else {
            Ok(Self(v.to_owned()))
        }
    }
    pub fn as_str(&self) -> &str { &self.0 }
}

impl<'de, const N: usize> Deserialize<'de> for TrimmedMax<N> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// `TrimmedString.check(isMaxLength(N))`: trimmed, may be empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct TrimmedMaxOrEmpty<const N: usize>(String);

impl<const N: usize> TrimmedMaxOrEmpty<N> {
    pub fn new(value: impl AsRef<str>) -> Result<Self, CheckError> {
        let v = value.as_ref().trim();
        if v.encode_utf16().count() > N { Err(CheckError("a string within its maximum length")) } else { Ok(Self(v.to_owned())) }
    }
    pub fn as_str(&self) -> &str { &self.0 }
}

impl<'de, const N: usize> Deserialize<'de> for TrimmedMaxOrEmpty<N> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// `Schema.String.check(isMaxLength(N))`: untrimmed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct MaxStr<const N: usize>(String);

impl<const N: usize> MaxStr<N> {
    pub fn new(value: impl Into<String>) -> Result<Self, CheckError> {
        let v = value.into();
        if v.encode_utf16().count() > N { Err(CheckError("a string within its maximum length")) } else { Ok(Self(v)) }
    }
    pub fn as_str(&self) -> &str { &self.0 }
}

impl<'de, const N: usize> Deserialize<'de> for MaxStr<N> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// `IsoDateTime` is a plain string in the TS contract.
pub type IsoDateTime = String;
