//! Canonical immutable Git commit identities.

/// A canonical full lowercase commit OID accepted from the storage boundary.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanonicalCommitOid(String);

impl CanonicalCommitOid {
    /// Parse a full lowercase Git commit OID in SHA-1 or SHA-256 format.
    pub fn parse(oid: impl Into<String>) -> Result<Self, CommitOidError> {
        let oid = oid.into();
        if matches!(oid.len(), 40 | 64)
            && oid
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            Ok(Self(oid))
        } else {
            Err(CommitOidError(oid))
        }
    }

    /// The canonical full OID string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, thiserror::Error)]
#[error("non-canonical commit OID: {0}")]
pub struct CommitOidError(String);
