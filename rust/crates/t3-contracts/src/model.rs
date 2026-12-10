//! Port of packages/contracts/src/model.ts.

use crate::base::TrimmedNonEmpty;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderOptionChoice {
    pub id: TrimmedNonEmpty,
    pub label: TrimmedNonEmpty,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<TrimmedNonEmpty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SelectRole { Reasoning, Mode }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BooleanRole { Mode }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ProviderOptionDescriptor {
    #[serde(rename_all = "camelCase")]
    Select {
        id: TrimmedNonEmpty,
        label: TrimmedNonEmpty,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<TrimmedNonEmpty>,
        options: Vec<ProviderOptionChoice>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        current_value: Option<TrimmedNonEmpty>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prompt_injected_values: Option<Vec<TrimmedNonEmpty>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        role: Option<SelectRole>,
    },
    #[serde(rename_all = "camelCase")]
    Boolean {
        id: TrimmedNonEmpty,
        label: TrimmedNonEmpty,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<TrimmedNonEmpty>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        current_value: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        role: Option<BooleanRole>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ProviderOptionSelectionValue {
    Bool(bool),
    String(TrimmedNonEmpty),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderOptionSelection {
    pub id: TrimmedNonEmpty,
    pub value: ProviderOptionSelectionValue,
}

/// Canonical form is an array; the legacy `{id: value}` object form still decodes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ProviderOptionSelections(pub Vec<ProviderOptionSelection>);

impl<'de> Deserialize<'de> for ProviderOptionSelections {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Array(Vec<ProviderOptionSelection>),
            Object(serde_json::Map<String, serde_json::Value>),
        }
        Ok(Self(match Raw::deserialize(d)? {
            Raw::Array(v) => v,
            Raw::Object(map) => coerce_legacy_options(&map),
        }))
    }
}

fn coerce_legacy_options(map: &serde_json::Map<String, serde_json::Value>) -> Vec<ProviderOptionSelection> {
    map.iter()
        .filter_map(|(key, raw)| {
            let id = TrimmedNonEmpty::new(key).ok()?;
            let value = match raw {
                serde_json::Value::String(s) => ProviderOptionSelectionValue::String(TrimmedNonEmpty::new(s).ok()?),
                serde_json::Value::Bool(b) => ProviderOptionSelectionValue::Bool(*b),
                _ => return None,
            };
            Some(ProviderOptionSelection { id, value })
        })
        .collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelCapabilities {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_descriptors: Option<Vec<ProviderOptionDescriptor>>,
    /// Sent in place of `optionDescriptors` to clients that ask for `modelCapabilityProfiles`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_profile_id: Option<TrimmedNonEmpty>,
}

// shortcut: ForwardCompatibleArray (drops unreadable elements) not ported yet; strict Vec until forward-compat helpers land.
pub type ModelCapabilityProfiles = BTreeMap<TrimmedNonEmpty, Vec<ProviderOptionDescriptor>>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomModelEntry {
    pub slug: TrimmedNonEmpty,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<TrimmedNonEmpty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<ModelCapabilities>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CustomModelSetting {
    Slug(String),
    Entry(CustomModelEntry),
}

pub const DEFAULT_MODEL: &str = "gpt-6-astra";
/// First model present in model/list wins; otherwise use Codex's isDefault.
pub const PREFERRED_DEFAULT_CODEX_MODELS: &[&str] = &[DEFAULT_MODEL, "gpt-5.6-sol", "gpt-5.6-terra"];
pub const DEFAULT_TEXT_GENERATION_MODEL: &str = "gpt-6-luna";
/// The model an Antigravity instance advertises as its default. Never send this ID to ACP.
pub const ANTIGRAVITY_DEFAULT_MODEL: &str = "antigravity-default";
pub const DEFAULT_TEXT_GENERATION_REASONING_EFFORT: &str = "low";
/// Let Muse pick the account's default model. Never send this ID to Muse.
pub const MUSE_DEFAULT_MODEL: &str = "default";

pub fn default_model_for_provider(driver: &str) -> Option<&'static str> {
    Some(match driver {
        "codex" => DEFAULT_MODEL,
        "claudeAgent" => "claude-opus-5-5",
        "cursor" => "auto",
        "fx" => "default",
        // Keeps the Kiro session's current model; real models come from its `model` config option.
        "kiro" => "default",
        "muse" => MUSE_DEFAULT_MODEL,
        "acpRegistry" => "default",
        // "default" defers to the user's own Pi settings.json model selection.
        "pi" => "default",
        "opencode" => "openai/gpt-5",
        "antigravity" => ANTIGRAVITY_DEFAULT_MODEL,
        _ => return None,
    })
}

pub fn default_text_generation_model_for_provider(driver: &str) -> Option<&'static str> {
    Some(match driver {
        "codex" => DEFAULT_TEXT_GENERATION_MODEL,
        "antigravity" => ANTIGRAVITY_DEFAULT_MODEL,
        "claudeAgent" => "claude-haiku-5-5",
        "cursor" => "composer-2.5",
        "opencode" => "opencode/big-pickle",
        _ => return None,
    })
}

/// `None` when the provider has no alias table; `Some(None)`-style lookups go through `resolve_model_alias`.
pub fn model_slug_alias(driver: &str, slug: &str) -> Option<&'static str> {
    Some(match (driver, slug) {
        ("codex", "gpt-5-codex" | "5.4") => "gpt-5.4",
        ("codex", "5.3" | "gpt-5.3") => "gpt-5.3-codex",
        ("codex", "5.3-spark" | "gpt-5.3-spark") => "gpt-5.3-codex-spark",
        ("cursor", "composer") => "composer-2.5",
        ("cursor", "composer-1.5" | "composer-1") => "composer-1.5",
        ("cursor", "opus-4.6-thinking" | "opus-4.6") => "claude-opus-4-6",
        ("cursor", "sonnet-4.6-thinking" | "sonnet-4.6") => "claude-sonnet-4-6",
        ("cursor", "opus-4.5-thinking" | "opus-4.5") => "claude-opus-4-5",
        _ => return None,
    })
}

pub fn provider_display_name(driver: &str) -> Option<&'static str> {
    Some(match driver {
        "antigravity" => "Antigravity",
        "codex" => "Codex",
        "claudeAgent" => "Claude",
        "cursor" => "Grok Build",
        "grok" => "Grok Build (legacy ACP)",
        "fx" => "fx",
        "kiro" => "Kiro",
        "muse" => "Muse Code",
        "acpRegistry" => "ACP Registry",
        "pi" => "Pi",
        "opencode" => "OpenCode",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn legacy_object_selections() {
        let s: ProviderOptionSelections =
            serde_json::from_value(json!({" effort ":" high ","fast":true,"bad":3,"  ":"x","empty":"  "})).unwrap();
        assert_eq!(s.0.len(), 2);
        assert!(s.0.iter().any(|o| o.id.as_str() == "effort"
            && o.value == ProviderOptionSelectionValue::String(TrimmedNonEmpty::new("high").unwrap())));
    }

    #[test]
    fn array_selections_and_descriptors() {
        let s: ProviderOptionSelections = serde_json::from_value(json!([{"id":"a","value":false}])).unwrap();
        assert_eq!(s.0[0].value, ProviderOptionSelectionValue::Bool(false));
        let d: ProviderOptionDescriptor = serde_json::from_value(
            json!({"type":"select","id":"e","label":"Effort","options":[{"id":"low","label":"Low"}],"role":"reasoning"}),
        ).unwrap();
        assert!(matches!(d, ProviderOptionDescriptor::Select { role: Some(SelectRole::Reasoning), .. }));
    }

    #[test]
    fn tables() {
        assert_eq!(default_model_for_provider("claudeAgent"), Some("claude-opus-5-5"));
        assert_eq!(model_slug_alias("codex", "5.3"), Some("gpt-5.3-codex"));
        assert_eq!(provider_display_name("cursor"), Some("Grok Build"));
    }
}
