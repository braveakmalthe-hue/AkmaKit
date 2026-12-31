use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::core::error::{AppError, AppResult};

const SHA256_HEX_LENGTH: usize = 64;
const HASH_BUFFER_SIZE: usize = 64 * 1024;

/// A validated, lowercase SHA-256 digest in hexadecimal form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sha256Checksum(String);

impl Sha256Checksum {
    /// Parse exactly 64 hexadecimal characters, ignoring surrounding whitespace and case.
    pub fn parse(value: &str) -> AppResult<Self> {
        let trimmed = value.trim();
        if trimmed.len() != SHA256_HEX_LENGTH
            || !trimmed.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(AppError::validation(
                "invalid_sha256",
                "SHA-256 checksum must contain exactly 64 hexadecimal characters.",
            ));
        }
        Ok(Self(trimmed.to_ascii_lowercase()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Sha256Checksum {
    type Error = AppError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<Sha256Checksum> for String {
    fn from(value: Sha256Checksum) -> Self {
        value.0
    }
}

/// Structured result of comparing an expected SHA-256 value with the calculated value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecksumVerification {
    pub algorithm: String,
    pub expected: String,
    pub actual: String,
    pub matched: bool,
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (left_byte, right_byte) in left.iter().zip(right) {
        difference |= left_byte ^ right_byte;
    }
    difference == 0
}

/// Compare two validated SHA-256 hexadecimal strings in constant time.
pub fn compare_sha256(expected: &Sha256Checksum, actual: &Sha256Checksum) -> ChecksumVerification {
    let matched = constant_time_eq(expected.as_str().as_bytes(), actual.as_str().as_bytes());
    ChecksumVerification {
        algorithm: "sha256".to_string(),
        expected: expected.as_str().to_string(),
        actual: actual.as_str().to_string(),
        matched,
    }
}

/// Stream a file through SHA-256 and return its lowercase hexadecimal digest.
pub fn hash_file_sha256(path: &Path) -> AppResult<String> {
    let mut file = File::open(path).map_err(|error| {
        AppError::from_io(format!("Could not open file {}", path.display()), error)
    })?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; HASH_BUFFER_SIZE];

    loop {
        let read = file.read(&mut buffer).map_err(|error| {
            AppError::from_io(format!("Could not read file {}", path.display()), error)
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(SHA256_HEX_LENGTH);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

/// Verify a file against a trusted expected checksum. A mismatch is an integrity error.
pub fn verify_file_sha256(
    path: &Path,
    expected: &Sha256Checksum,
) -> AppResult<ChecksumVerification> {
    let actual_hex = hash_file_sha256(path)?;
    let actual = Sha256Checksum::parse(&actual_hex)?;
    let verification = compare_sha256(expected, &actual);
    if !verification.matched {
        return Err(AppError::integrity(
            "checksum_mismatch",
            format!(
                "SHA-256 checksum mismatch: expected {}, got {}.",
                verification.expected, verification.actual
            ),
        ));
    }
    Ok(verification)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use sha2::{Digest, Sha256};

    use super::{compare_sha256, hash_file_sha256, verify_file_sha256, Sha256Checksum};
    use crate::core::error::ErrorCategory;
    use crate::core::filesystem::ManagedTempDir;

    const HELLO_SHA256: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    #[test]
    fn parses_valid_sha256_and_rejects_invalid_values() {
        let parsed = Sha256Checksum::parse(
            "  2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824 ",
        )
        .expect("valid checksum");
        assert_eq!(parsed.as_str(), HELLO_SHA256);

        let bad_values = vec![
            "".to_string(),
            "abc".to_string(),
            "a".repeat(63),
            "a".repeat(65),
            "g".repeat(64),
            format!("{}zz", "a".repeat(62)),
        ];
        for bad in bad_values {
            let error = Sha256Checksum::parse(&bad).expect_err("invalid checksum");
            assert_eq!(error.category(), ErrorCategory::Validation);
            assert_eq!(error.code(), "invalid_sha256");
        }

        let error = serde_json::from_str::<Sha256Checksum>("\"bad\"")
            .expect_err("serde must validate checksum format");
        assert!(error.to_string().contains("64 hexadecimal"));
    }

    #[test]
    fn verifies_matching_sha256_and_rejects_mismatch() {
        let temp = ManagedTempDir::create("checksum").expect("temp dir");
        let file = temp.path().join("hello.txt");
        fs::write(&file, b"hello").expect("write fixture");

        let expected = Sha256Checksum::parse(HELLO_SHA256).expect("expected");
        assert_eq!(hash_file_sha256(&file).expect("hash"), HELLO_SHA256);

        let result = verify_file_sha256(&file, &expected).expect("checksum should match");
        assert!(result.matched);
        assert_eq!(result.algorithm, "sha256");
        assert_eq!(result.actual, HELLO_SHA256);

        let wrong = Sha256Checksum::parse(&"0".repeat(64)).expect("wrong");
        let error = verify_file_sha256(&file, &wrong).expect_err("mismatch must fail");
        assert_eq!(error.category(), ErrorCategory::Integrity);
        assert_eq!(error.code(), "checksum_mismatch");
        assert!(error.message().contains("checksum mismatch"));
    }

    #[test]
    fn compare_reports_non_matching_without_error() {
        let left = Sha256Checksum::parse(HELLO_SHA256).expect("left");
        let right = Sha256Checksum::parse(&"0".repeat(64)).expect("right");

        let result = compare_sha256(&left, &right);
        assert!(!result.matched);
        assert_eq!(result.expected, HELLO_SHA256);

        let same = compare_sha256(&left, &left);
        assert!(same.matched);
    }

    #[test]
    fn hashes_empty_file_to_known_digest() {
        let temp = ManagedTempDir::create("checksum-empty").expect("temp dir");
        let file = temp.path().join("empty.bin");
        fs::write(&file, b"").expect("write empty fixture");

        assert_eq!(hash_file_sha256(&file).expect("hash"), EMPTY_SHA256);
    }

    #[test]
    fn streams_files_larger_than_the_hash_buffer() {
        let temp = ManagedTempDir::create("checksum-large").expect("temp dir");
        let file = temp.path().join("large.bin");
        let data = vec![0x5au8; 200 * 1024];
        fs::write(&file, &data).expect("write large fixture");

        let expected = Sha256::digest(&data);
        let mut expected_hex = String::new();
        for byte in expected {
            use std::fmt::Write as _;
            let _ = write!(expected_hex, "{byte:02x}");
        }

        assert_eq!(hash_file_sha256(&file).expect("hash"), expected_hex);
    }
}
