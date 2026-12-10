//! Port of packages/contracts/src/chatAttachment.ts.

use crate::base::{BoundedInt, IsoDateTime, MessageId, NonNegativeInt, PositiveInt, ThreadId, TrimmedMax, TrimmedMaxOrEmpty};
use crate::compat::ErrorTag;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

pub const PROVIDER_SEND_TURN_MAX_INPUT_CHARS: usize = 120_000;
pub const PROVIDER_SEND_TURN_MAX_ATTACHMENTS: usize = 100;
pub const PROVIDER_SEND_TURN_MAX_IMAGE_BYTES: i64 = 10 * 1024 * 1024;
const PROVIDER_SEND_TURN_MAX_TOTAL_IMAGE_BYTES: i64 = 80 * 1024 * 1024;
pub const PROVIDER_SEND_TURN_MAX_FILE_BYTES: i64 = 50 * 1024 * 1024;
pub const PROVIDER_SEND_TURN_SUPPORTED_IMAGE_MIME_TYPES: [&str; 4] = ["image/gif", "image/jpeg", "image/png", "image/webp"];
const PROVIDER_SEND_TURN_MAX_IMAGE_DATA_URL_CHARS: usize = 14_000_000;

pub fn is_provider_send_turn_supported_image_mime_type(mime_type: &str) -> bool {
    let lower = mime_type.to_ascii_lowercase();
    PROVIDER_SEND_TURN_SUPPORTED_IMAGE_MIME_TYPES.contains(&lower.as_str())
}

fn starts_with_ci(v: &str, prefix: &str) -> bool {
    v.len() >= prefix.len() && v.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
}

crate::checked_string!(
    ChatAttachmentId, max = 128,
    check = |v| v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
    expected = "an attachment id"
);
crate::checked_string!(ImageMimeType, max = 100, check = |v| starts_with_ci(v, "image/"), expected = "an image MIME type");
crate::checked_string!(
    PngDataUrl, max = 100_000, check = |v| starts_with_ci(v, "data:image/png;base64,"), expected = "a PNG data URL"
);

pub const SNAP_SHOT_ACCESSIBLE_TEXT_MAX_CHARS: usize = 32_000;
pub const SNAP_SHOT_ACCESSIBILITY_MAX_NODES: usize = 10_000;
pub const SNAP_SHOT_ACCESSIBILITY_MAX_SERIALIZED_CHARS: usize = 32_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapShotAccessibilityBounds {
    pub x: NonNegativeInt,
    pub y: NonNegativeInt,
    pub width: PositiveInt,
    pub height: PositiveInt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckedState { On, Off, Mixed }

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapShotAccessibilityState {
    #[serde(default, skip_serializing_if = "Option::is_none")] pub active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub busy: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub checked: Option<CheckedState>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub editable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub expanded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub focused: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub selected: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub visible: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapShotAccessibilityNode {
    pub role: TrimmedMax<100>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub name: Option<TrimmedMax<1_000>>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub value: Option<TrimmedMax<8_000>>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub description: Option<TrimmedMax<2_000>>,
    pub bounds: Option<SnapShotAccessibilityBounds>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub state: Option<SnapShotAccessibilityState>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "max32_actions")]
    pub actions: Option<Vec<TrimmedMax<100>>>,
    pub children: Vec<SnapShotAccessibilityNode>,
}

fn max32_actions<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<TrimmedMax<100>>>, D::Error> {
    let v = Vec::<TrimmedMax<100>>::deserialize(d)?;
    if v.len() > 32 { Err(D::Error::custom("at most 32 actions")) } else { Ok(Some(v)) }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageSize { pub width: PositiveInt, pub height: PositiveInt }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "format", rename_all = "kebab-case")]
enum SnapShotAccessibilityWire {
    FlatText { text: TrimmedMax<SNAP_SHOT_ACCESSIBLE_TEXT_MAX_CHARS>, truncated: bool },
    #[serde(rename_all = "camelCase")]
    ElementTree { coordinate_space: CapturedImage, image_size: ImageSize, truncated: bool, root: SnapShotAccessibilityNode },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CapturedImage { #[serde(rename = "captured-image")] CapturedImage }

/// Flat text, or an element tree capped by node count and serialized size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapShotAccessibility {
    FlatText { text: TrimmedMax<SNAP_SHOT_ACCESSIBLE_TEXT_MAX_CHARS>, truncated: bool },
    ElementTree { image_size: ImageSize, truncated: bool, root: SnapShotAccessibilityNode },
}

impl SnapShotAccessibility {
    fn to_wire(&self) -> SnapShotAccessibilityWire {
        match self.clone() {
            Self::FlatText { text, truncated } => SnapShotAccessibilityWire::FlatText { text, truncated },
            Self::ElementTree { image_size, truncated, root } => SnapShotAccessibilityWire::ElementTree {
                coordinate_space: CapturedImage::CapturedImage, image_size, truncated, root,
            },
        }
    }

    /// Same limits the TS filter enforces.
    pub fn validate(&self) -> Result<(), String> {
        let Self::ElementTree { root, .. } = self else { return Ok(()) };
        let mut nodes = 0usize;
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            nodes += 1;
            if nodes > SNAP_SHOT_ACCESSIBILITY_MAX_NODES {
                return Err(format!("Accessibility trees must not exceed {SNAP_SHOT_ACCESSIBILITY_MAX_NODES} nodes."));
            }
            stack.extend(node.children.iter());
        }
        let len = serde_json::to_string(&self.to_wire()).map_err(|e| e.to_string())?.encode_utf16().count();
        if len > SNAP_SHOT_ACCESSIBILITY_MAX_SERIALIZED_CHARS {
            return Err(format!(
                "Accessibility trees must not exceed {SNAP_SHOT_ACCESSIBILITY_MAX_SERIALIZED_CHARS} serialized characters."
            ));
        }
        Ok(())
    }
}

impl Serialize for SnapShotAccessibility {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { self.to_wire().serialize(s) }
}

impl<'de> Deserialize<'de> for SnapShotAccessibility {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let a = match SnapShotAccessibilityWire::deserialize(d)? {
            SnapShotAccessibilityWire::FlatText { text, truncated } => Self::FlatText { text, truncated },
            SnapShotAccessibilityWire::ElementTree { image_size, truncated, root, .. } => Self::ElementTree { image_size, truncated, root },
        };
        a.validate().map_err(D::Error::custom)?;
        Ok(a)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapShotKind { #[serde(rename = "snap-shot")] SnapShot }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapShotSource {
    pub kind: SnapShotKind,
    pub captured_at: IsoDateTime,
    pub app_name: TrimmedMax<255>,
    pub window_title: TrimmedMaxOrEmpty<1_000>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accessible_text: Option<TrimmedMax<SNAP_SHOT_ACCESSIBLE_TEXT_MAX_CHARS>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accessibility: Option<SnapShotAccessibility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_identifier: Option<TrimmedMax<255>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_icon_data_url: Option<PngDataUrl>,
}

pub type ImageBytes = BoundedInt<0, PROVIDER_SEND_TURN_MAX_IMAGE_BYTES>;
pub type FileBytes = BoundedInt<1, PROVIDER_SEND_TURN_MAX_FILE_BYTES>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatImageAttachment {
    pub id: ChatAttachmentId,
    pub name: TrimmedMax<255>,
    pub mime_type: ImageMimeType,
    pub size_bytes: ImageBytes,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SnapShotSource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "_tag")]
pub enum PastedTextAttachmentSource { #[serde(rename = "pasted-text")] PastedText }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatFileAttachment {
    pub id: ChatAttachmentId,
    pub name: TrimmedMax<255>,
    pub mime_type: TrimmedMax<100>,
    pub size_bytes: FileBytes,
    /// Keep path-only so agents inspect selectively without consuming the context folding preserves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<PastedTextAttachmentSource>,
}

/// Accepts unknown attachment types for older readers; malformed known types must fail their own schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatUnknownAttachment {
    #[serde(rename = "type")]
    pub kind: TrimmedMax<50>,
    pub id: ChatAttachmentId,
    pub name: TrimmedMax<255>,
    pub mime_type: TrimmedMax<100>,
    pub size_bytes: NonNegativeInt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatAttachment {
    Image(Box<ChatImageAttachment>),
    File(ChatFileAttachment),
    Unknown(ChatUnknownAttachment),
}

impl ChatAttachment {
    pub fn kind(&self) -> &str {
        match self { Self::Image(_) => "image", Self::File(_) => "file", Self::Unknown(u) => u.kind.as_str() }
    }
    pub fn mime_type(&self) -> &str {
        match self { Self::Image(a) => a.mime_type.as_str(), Self::File(a) => a.mime_type.as_str(), Self::Unknown(a) => a.mime_type.as_str() }
    }
    pub fn size_bytes(&self) -> i64 {
        match self { Self::Image(a) => a.size_bytes.get(), Self::File(a) => a.size_bytes.get(), Self::Unknown(a) => a.size_bytes.get() }
    }
}

fn with_type<T: Serialize, S: Serializer>(kind: &str, a: &T, s: S) -> Result<S::Ok, S::Error> {
    let mut v = serde_json::to_value(a).map_err(serde::ser::Error::custom)?;
    if let Some(o) = v.as_object_mut() {
        o.insert("type".into(), Value::String(kind.into()));
    }
    v.serialize(s)
}

impl Serialize for ChatAttachment {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Image(a) => with_type("image", a, s),
            Self::File(a) => with_type("file", a, s),
            Self::Unknown(a) => a.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for ChatAttachment {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut v = Value::deserialize(d)?;
        let kind = v.get("type").and_then(Value::as_str).map(|t| t.trim().to_owned());
        let strip = |v: &mut Value| { if let Some(o) = v.as_object_mut() { o.remove("type"); } };
        match kind.as_deref() {
            Some("image") => { strip(&mut v); serde_json::from_value(v).map(|a| Self::Image(Box::new(a))).map_err(D::Error::custom) }
            Some("file") => { strip(&mut v); serde_json::from_value(v).map(Self::File).map_err(D::Error::custom) }
            _ => serde_json::from_value(v).map(Self::Unknown).map_err(D::Error::custom),
        }
    }
}

/// Image or file only; used by user-input answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatImageOrFileAttachment {
    Image(Box<ChatImageAttachment>),
    File(ChatFileAttachment),
}

impl Serialize for ChatImageOrFileAttachment {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self { Self::Image(a) => with_type("image", a, s), Self::File(a) => with_type("file", a, s) }
    }
}

impl<'de> Deserialize<'de> for ChatImageOrFileAttachment {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match ChatAttachment::deserialize(d)? {
            ChatAttachment::Image(a) => Ok(Self::Image(a)),
            ChatAttachment::File(a) => Ok(Self::File(a)),
            ChatAttachment::Unknown(_) => Err(D::Error::custom("expected an image or file attachment")),
        }
    }
}

pub fn get_provider_attachment_limit_error(attachments: &[ChatAttachment]) -> Option<String> {
    if attachments.len() > PROVIDER_SEND_TURN_MAX_ATTACHMENTS {
        return Some(format!(
            "You can attach up to {PROVIDER_SEND_TURN_MAX_ATTACHMENTS} files per message or question response."
        ));
    }
    let image_bytes: i64 = attachments
        .iter()
        .filter(|a| a.kind() == "image" || is_provider_send_turn_supported_image_mime_type(a.mime_type()))
        .map(ChatAttachment::size_bytes)
        .sum();
    (image_bytes > PROVIDER_SEND_TURN_MAX_TOTAL_IMAGE_BYTES).then(|| {
        "Images can total up to 80 MiB per message or question response. Use smaller images or send fewer at once.".to_owned()
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageType { Image }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadChatImageAttachment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<ChatAttachmentId>,
    #[serde(rename = "type")]
    pub kind: ImageType,
    pub name: TrimmedMax<255>,
    pub mime_type: ImageMimeType,
    pub size_bytes: ImageBytes,
    pub data_url: TrimmedMax<PROVIDER_SEND_TURN_MAX_IMAGE_DATA_URL_CHARS>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SnapShotSource>,
}

pub type UploadChatAttachment = UploadChatImageAttachment;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistChatAttachmentsInput {
    pub thread_id: ThreadId,
    pub message_id: MessageId,
    pub attachments: Vec<UploadChatAttachment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistChatAttachmentsResult { pub attachments: Vec<ChatAttachment> }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersistChatAttachmentsError {
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Value>,
}
impl ErrorTag for PersistChatAttachmentsError { const TAG: &'static str = "PersistChatAttachmentsError"; }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn img(size: i64) -> Value {
        json!({"type":"image","id":"a1","name":"x.png","mimeType":"image/png","sizeBytes":size})
    }

    #[test]
    fn union_dispatch() {
        assert!(matches!(serde_json::from_value::<ChatAttachment>(img(5)).unwrap(), ChatAttachment::Image(_)));
        let u: ChatAttachment = serde_json::from_value(json!({"type":"video","id":"v","name":"v","mimeType":"video/mp4","sizeBytes":1})).unwrap();
        assert_eq!(u.kind(), "video");
        // Malformed known type must fail, not fall back to unknown.
        assert!(serde_json::from_value::<ChatAttachment>(img(PROVIDER_SEND_TURN_MAX_IMAGE_BYTES + 1)).is_err());
        assert!(serde_json::from_value::<ChatAttachment>(json!({"type":"file","id":"f","name":"f","mimeType":"t","sizeBytes":0})).is_err());
    }

    #[test]
    fn round_trip_keeps_type() {
        let a: ChatAttachment = serde_json::from_value(img(5)).unwrap();
        assert_eq!(serde_json::to_value(&a).unwrap()["type"], "image");
    }

    #[test]
    fn limits() {
        let one: ChatAttachment = serde_json::from_value(img(10 * 1024 * 1024)).unwrap();
        assert!(get_provider_attachment_limit_error(&vec![one.clone(); 8]).is_none());
        assert!(get_provider_attachment_limit_error(&vec![one.clone(); 9]).unwrap().contains("80 MiB"));
        let f: ChatAttachment = serde_json::from_value(json!({"type":"file","id":"f","name":"f","mimeType":"t","sizeBytes":1})).unwrap();
        assert!(get_provider_attachment_limit_error(&vec![f; 101]).unwrap().contains("up to 100"));
    }

    #[test]
    fn accessibility_tree() {
        let a: SnapShotAccessibility = serde_json::from_value(json!({
            "format":"element-tree","coordinateSpace":"captured-image","imageSize":{"width":1,"height":1},
            "truncated":false,"root":{"role":"window","bounds":null,"children":[]}
        })).unwrap();
        assert!(matches!(a, SnapShotAccessibility::ElementTree { .. }));
        assert!(serde_json::from_value::<SnapShotAccessibility>(json!({"format":"flat-text","text":"  ","truncated":false})).is_err());
    }
}
