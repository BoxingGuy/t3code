//! Port of the forward-compatible helpers in baseSchemas.ts and Effect's TaggedError wire shape.
//! Use with `#[serde(default, deserialize_with = "...")]`.

use serde::de::{DeserializeOwned, Deserializer, Error as _};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;

/// `ForwardCompatibleArray`: elements that fail to decode are dropped, not fatal.
pub fn fc_vec<'de, D: Deserializer<'de>, T: DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    Ok(Vec::<Value>::deserialize(d)?
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect())
}

/// `ForwardCompatibleArray` under an optional key.
pub fn fc_vec_opt<'de, D: Deserializer<'de>, T: DeserializeOwned>(d: D) -> Result<Option<Vec<T>>, D::Error> {
    fc_vec(d).map(Some)
}

/// `ForwardCompatibleOptional`, `ForwardCompatibleNullable`, `OmittedWhenNull`:
/// an unreadable value decodes as absent / null.
pub fn fc_option<'de, D: Deserializer<'de>, T: DeserializeOwned>(d: D) -> Result<Option<T>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(d)?).ok())
}

/// `ForwardCompatibleOptional(NullOr(X))`: absent and unreadable are `None`; explicit null is `Some(None)`.
pub fn fc_option_nullable<'de, D: Deserializer<'de>, T: DeserializeOwned>(d: D) -> Result<Option<Option<T>>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(d)?).ok())
}

/// A union whose wire form has a string tag field. Lists the tags this build knows.
pub trait TaggedUnion: Serialize + DeserializeOwned {
    const TAG: &'static str;
    const KNOWN: &'static [&'static str];
}

/// `ForwardCompatibleUnion`: an unknown tag decodes to `Unknown`; a known tag must decode in full.
/// Unknown members are decode-only; encoding one fails.
#[derive(Debug, Clone, PartialEq)]
pub enum FcUnion<T> {
    Known(T),
    Unknown { tag: String },
}

impl<'de, T: TaggedUnion> Deserialize<'de> for FcUnion<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        let tag = v
            .get(T::TAG)
            .and_then(Value::as_str)
            .ok_or_else(|| D::Error::custom(format!("missing string `{}`", T::TAG)))?;
        if T::KNOWN.contains(&tag) {
            serde_json::from_value(v).map(FcUnion::Known).map_err(D::Error::custom)
        } else {
            Ok(FcUnion::Unknown { tag: tag.to_owned() })
        }
    }
}

impl<T: Serialize> Serialize for FcUnion<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            FcUnion::Known(t) => t.serialize(s),
            FcUnion::Unknown { tag } => Err(serde::ser::Error::custom(format!("Unknown `{tag}` values are never sent."))),
        }
    }
}

/// `ForwardCompatibleUnionArray`: unknown members are dropped.
pub fn fc_union_vec<'de, D: Deserializer<'de>, T: TaggedUnion>(d: D) -> Result<Vec<T>, D::Error> {
    Ok(Vec::<FcUnion<T>>::deserialize(d)?
        .into_iter()
        .filter_map(|m| match m {
            FcUnion::Known(t) => Some(t),
            FcUnion::Unknown { .. } => None,
        })
        .collect())
}

/// Effect `Schema.TaggedError` wire shape: the fields plus `"_tag": "<Name>"`.
pub trait ErrorTag {
    const TAG: &'static str;
}

#[derive(Debug, Clone, PartialEq)]
pub struct TaggedError<T>(pub T);

impl<T: ErrorTag + Serialize> Serialize for TaggedError<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut v = serde_json::to_value(&self.0).map_err(serde::ser::Error::custom)?;
        let obj = v.as_object_mut().ok_or_else(|| serde::ser::Error::custom("tagged error must be an object"))?;
        obj.insert("_tag".into(), Value::String(T::TAG.into()));
        v.serialize(s)
    }
}

impl<'de, T: ErrorTag + DeserializeOwned> Deserialize<'de> for TaggedError<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut v = Value::deserialize(d)?;
        let tag = v.as_object_mut().and_then(|o| o.remove("_tag"));
        if tag.as_ref().and_then(Value::as_str) != Some(T::TAG) {
            return Err(D::Error::custom(format!("expected _tag {}", T::TAG)));
        }
        serde_json::from_value(v).map(TaggedError).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "kind", rename_all = "lowercase")]
    enum Shape { Dot { x: i64 } }
    impl TaggedUnion for Shape { const TAG: &'static str = "kind"; const KNOWN: &'static [&'static str] = &["dot"]; }

    #[derive(Debug, Deserialize)]
    struct Holder {
        #[serde(default, deserialize_with = "fc_vec")] nums: Vec<u8>,
        #[serde(default, deserialize_with = "fc_option")] opt: Option<u8>,
        #[serde(default, deserialize_with = "fc_union_vec")] shapes: Vec<Shape>,
    }

    #[test]
    fn drops_unreadable() {
        let h: Holder = serde_json::from_value(json!({"nums":[1,"x",300,2],"opt":"bad","shapes":[{"kind":"dot","x":1},{"kind":"star"}]})).unwrap();
        assert_eq!(h.nums, vec![1, 2]);
        assert_eq!(h.opt, None);
        assert_eq!(h.shapes, vec![Shape::Dot { x: 1 }]);
    }

    #[test]
    fn known_tag_must_decode() {
        assert!(serde_json::from_value::<FcUnion<Shape>>(json!({"kind":"dot"})).is_err());
        assert!(serde_json::to_value(FcUnion::<Shape>::Unknown { tag: "star".into() }).is_err());
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Oops { detail: String }
    impl ErrorTag for Oops { const TAG: &'static str = "Oops"; }

    #[test]
    fn tagged_error_wire() {
        let v = serde_json::to_value(TaggedError(Oops { detail: "d".into() })).unwrap();
        assert_eq!(v, json!({"_tag":"Oops","detail":"d"}));
        assert!(serde_json::from_value::<TaggedError<Oops>>(json!({"_tag":"Nope","detail":"d"})).is_err());
    }
}
