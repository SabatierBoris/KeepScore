//! What surrounds the content of every file: a format version and a checksum.

use domain::UnreadableReason;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::value::{RawValue, to_raw_value};
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize)]
struct Envelope {
    version: u32,
    /// Detects accidental damage. It covers the exact text of the content.
    sha256: String,
    content: Box<RawValue>,
}

fn checksum(content: &RawValue) -> String {
    let digest = Sha256::digest(content.get());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn write(version: u32, content: &impl Serialize) -> serde_json::Result<Vec<u8>> {
    let content = to_raw_value(content)?;
    serde_json::to_vec(&Envelope {
        version,
        sha256: checksum(&content),
        content,
    })
}

/// The content of a file, if it has this version and is intact.
pub fn read<T: DeserializeOwned>(version: u32, file: &[u8]) -> Result<T, UnreadableReason> {
    /// Read first, as a newer version may have changed everything else.
    #[derive(Deserialize)]
    struct Version {
        version: u32,
    }

    let damaged = |_| UnreadableReason::Damaged;
    let found: Version = serde_json::from_slice(file).map_err(damaged)?;
    if found.version > version {
        return Err(UnreadableReason::Newer);
    }
    let envelope: Envelope = serde_json::from_slice(file).map_err(damaged)?;
    // When version 2 exists, version 1 is upgraded here
    if envelope.version != version || envelope.sha256 != checksum(&envelope.content) {
        return Err(UnreadableReason::Damaged);
    }
    serde_json::from_str(envelope.content.get()).map_err(damaged)
}
