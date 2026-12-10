//! Port of packages/contracts/src/secretReference.ts.

use serde::{Deserialize, Serialize};

fn is_secret_slug(v: &str) -> bool {
    let mut chars = v.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

crate::checked_string!(
    /// May start with a digit, so a provider named "1Password" fits.
    SecretProviderId, max = 64, check = is_secret_slug, expected = "a secret provider slug"
);
crate::checked_string!(
    SecretReferencePath, max = 1024, check = |v| !v.contains(['\r', '\n']), expected = "a single-line secret path"
);

/// Points at a secret held by a configured secret provider; the secret itself is never stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretReference {
    pub provider: SecretProviderId,
    pub reference: SecretReferencePath,
}
