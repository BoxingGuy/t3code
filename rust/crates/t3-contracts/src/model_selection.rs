//! Port of packages/contracts/src/modelSelection.ts.

use crate::base::TrimmedNonEmpty;
use crate::model::ProviderOptionSelections;
use crate::provider_instance::ProviderInstanceId;
use serde::{Deserialize, Deserializer, Serialize};

/// Encodes as `{instanceId, model, options?}`. Decodes legacy `provider` in place of `instanceId`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelSelection {
    pub instance_id: ProviderInstanceId,
    pub model: TrimmedNonEmpty,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<ProviderOptionSelections>,
}

impl<'de> Deserialize<'de> for ModelSelection {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Source {
            #[serde(default)]
            provider: Option<serde_json::Value>,
            #[serde(default)]
            instance_id: Option<ProviderInstanceId>,
            model: TrimmedNonEmpty,
            #[serde(default)]
            options: Option<ProviderOptionSelections>,
        }
        let raw = Source::deserialize(d)?;
        let instance_id = match (raw.instance_id, raw.provider) {
            (Some(id), _) => id,
            (None, Some(serde_json::Value::String(p))) => ProviderInstanceId::new(p).map_err(serde::de::Error::custom)?,
            _ => return Err(serde::de::Error::missing_field("instanceId")),
        };
        Ok(Self { instance_id, model: raw.model, options: raw.options })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn legacy_provider_field() {
        let m: ModelSelection = serde_json::from_value(json!({"provider":"codex","model":" gpt ","options":null})).unwrap();
        assert_eq!(m.instance_id.as_str(), "codex");
        assert_eq!(m.options, None);
        assert_eq!(serde_json::to_value(&m).unwrap(), json!({"instanceId":"codex","model":"gpt"}));
    }

    #[test]
    fn instance_id_wins() {
        let m: ModelSelection = serde_json::from_value(json!({"provider":"a","instanceId":"b","model":"m"})).unwrap();
        assert_eq!(m.instance_id.as_str(), "b");
    }
}
