//! Port of packages/contracts/src/providerInstance.ts.

use crate::base::TrimmedNonEmpty;
use crate::secret_reference::SecretReference;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

fn is_provider_slug(v: &str) -> bool {
    let mut chars = v.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn is_env_name(v: &str) -> bool {
    let mut chars = v.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

crate::checked_string!(ProviderDriverKind, max = 64, check = is_provider_slug, expected = "a provider slug");
crate::checked_string!(ProviderInstanceId, max = 64, check = is_provider_slug, expected = "a provider slug");
crate::checked_string!(
    ProviderInstanceEnvironmentVariableName, max = 128, check = is_env_name, expected = "an environment variable name"
);

/// Driver-kind ids keep stored selections routable without migration.
pub fn default_instance_id_for_driver(driver: &ProviderDriverKind) -> ProviderInstanceId {
    ProviderInstanceId(driver.as_str().to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvValue {
    Plain(String),
    Secret(SecretReference),
}

/// In memory: value is plain or a secret reference. On the wire a reference is stored
/// beside an empty `value` so older servers and clients still decode it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderInstanceEnvironmentVariable {
    pub name: ProviderInstanceEnvironmentVariableName,
    pub value: EnvValue,
    pub sensitive: bool,
    pub value_redacted: Option<bool>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredEnvVar {
    name: ProviderInstanceEnvironmentVariableName,
    #[serde(default)]
    value: String,
    #[serde(default)]
    sensitive: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    value_redacted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    secret: Option<SecretReference>,
}

impl Serialize for ProviderInstanceEnvironmentVariable {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (value, secret) = match &self.value {
            EnvValue::Plain(v) => (v.clone(), None),
            EnvValue::Secret(r) => (String::new(), Some(r.clone())),
        };
        StoredEnvVar {
            name: self.name.clone(),
            value,
            sensitive: self.sensitive,
            value_redacted: self.value_redacted,
            secret,
        }
        .serialize(s)
    }
}

impl<'de> Deserialize<'de> for ProviderInstanceEnvironmentVariable {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let st = StoredEnvVar::deserialize(d)?;
        Ok(match st.secret {
            Some(r) => Self { name: st.name, value: EnvValue::Secret(r), sensitive: true, value_redacted: st.value_redacted },
            None => Self { name: st.name, value: EnvValue::Plain(st.value), sensitive: st.sensitive, value_redacted: st.value_redacted },
        })
    }
}

pub type ProviderInstanceEnvironment = Vec<ProviderInstanceEnvironmentVariable>;

/// Whether T3 may read this provider's local usage files and sign-in. Unset means not asked yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderUsageAccess { Allowed, Denied }

/// Drivers decode their own config; unknown-driver envelopes round-trip verbatim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInstanceConfig {
    pub driver: ProviderDriverKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<TrimmedNonEmpty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<TrimmedNonEmpty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<ProviderInstanceEnvironment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_access: Option<ProviderUsageAccess>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<serde_json::Value>,
}

impl ProviderInstanceConfig {
    pub fn new(driver: ProviderDriverKind) -> Self {
        Self { driver, display_name: None, accent_color: None, environment: None, enabled: None, usage_access: None, config: None }
    }
}

/// The user's answer recorded on an instance; a default instance with no entry gets one.
pub fn with_provider_usage_access(
    instance: Option<ProviderInstanceConfig>,
    driver: ProviderDriverKind,
    usage_access: ProviderUsageAccess,
) -> ProviderInstanceConfig {
    let mut i = instance.unwrap_or_else(|| ProviderInstanceConfig::new(driver));
    i.usage_access = Some(usage_access);
    i
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "lowercase")]
pub enum ProviderInstanceMutation {
    Create { #[serde(rename = "instanceId")] instance_id: ProviderInstanceId, instance: ProviderInstanceConfig },
    Upsert { #[serde(rename = "instanceId")] instance_id: ProviderInstanceId, instance: ProviderInstanceConfig },
    Remove { #[serde(rename = "instanceId")] instance_id: ProviderInstanceId },
}

pub type ProviderInstanceConfigMap = BTreeMap<ProviderInstanceId, ProviderInstanceConfig>;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn slugs() {
        assert!(ProviderDriverKind::new("claudeAgent").is_ok());
        assert!(ProviderDriverKind::new("1bad").is_err());
        assert!(ProviderDriverKind::new("a".repeat(65)).is_err());
    }

    #[test]
    fn env_secret_round_trip() {
        let wire = json!({"name":"KEY","value":"","sensitive":false,"secret":{"provider":"1Password","reference":"op://v/i"}});
        let v: ProviderInstanceEnvironmentVariable = serde_json::from_value(wire).unwrap();
        assert!(v.sensitive && matches!(v.value, EnvValue::Secret(_)));
        let back = serde_json::to_value(&v).unwrap();
        assert_eq!(back["value"], "");
        assert_eq!(back["secret"]["provider"], "1Password");
    }

    #[test]
    fn env_defaults() {
        let v: ProviderInstanceEnvironmentVariable = serde_json::from_value(json!({"name":"A"})).unwrap();
        assert_eq!(v.value, EnvValue::Plain(String::new()));
        assert!(!v.sensitive);
    }

    #[test]
    fn mutation_tagged() {
        let m: ProviderInstanceMutation = serde_json::from_value(json!({"operation":"remove","instanceId":"codex"})).unwrap();
        assert!(matches!(m, ProviderInstanceMutation::Remove { .. }));
    }
}
