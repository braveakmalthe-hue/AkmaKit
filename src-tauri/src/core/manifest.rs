use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use url::Url;

use crate::core::checksum::Sha256Checksum;
use crate::core::error::{AppError, AppResult};

/// The only manifest schema version accepted in this phase.
pub const SUPPORTED_MANIFEST_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetOs {
    Linux,
    Windows,
    Macos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TargetArchitecture {
    #[serde(rename = "x86_64")]
    X86_64,
    #[serde(rename = "aarch64")]
    Aarch64,
    #[serde(rename = "x86")]
    X86,
    #[serde(rename = "arm")]
    Arm,
}

/// Serialized manifest document. Fields use `snake_case` in both JSON and TOML.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ToolManifest {
    pub schema_version: u32,
    pub tool_id: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub artifacts: Vec<ManifestArtifact>,
}

/// One artifact entry from a manifest document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ManifestArtifact {
    pub version: String,
    pub os: TargetOs,
    pub arch: TargetArchitecture,
    pub download_url: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
}

/// A manifest entry after validating URLs, checksums, versions and duplicate targets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedArtifact {
    pub version: String,
    pub os: TargetOs,
    pub arch: TargetArchitecture,
    pub download_url: Url,
    pub sha256: Sha256Checksum,
    pub size_bytes: Option<u64>,
}

/// A manifest that passed validation and can be used by later installers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedManifest {
    pub schema_version: u32,
    pub tool_id: String,
    pub display_name: String,
    pub description: Option<String>,
    pub artifacts: Vec<ValidatedArtifact>,
}

impl ValidatedManifest {
    /// Return artifacts that match a target operating system and architecture.
    pub fn artifacts_for(&self, os: TargetOs, arch: TargetArchitecture) -> Vec<&ValidatedArtifact> {
        self.artifacts
            .iter()
            .filter(|artifact| artifact.os == os && artifact.arch == arch)
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestFormat {
    Json,
    Toml,
}

fn invalid_manifest(message: impl Into<String>) -> AppError {
    AppError::validation("invalid_manifest", message)
}

fn validate_tool_id(value: &str) -> AppResult<()> {
    let valid = !value.is_empty()
        && value.len() <= 64
        && value == value.trim()
        && value
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
        && value.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-'
                || character == '_'
        });
    if !valid {
        return Err(invalid_manifest(
            "tool_id must start with a lowercase letter or digit and use only lowercase letters, digits, hyphens, or underscores (maximum 64 characters).",
        ));
    }
    Ok(())
}

/// Version strings must be explicit pinned values, not the word "latest".
pub fn is_valid_version_string(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= 64
        && version
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphanumeric())
        && version.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | '+')
        })
        && version.chars().any(|character| character.is_ascii_digit())
}

fn is_loopback_host(url: &Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        Some(url::Host::Ipv4(address)) => address.is_loopback(),
        Some(url::Host::Ipv6(address)) => address.is_loopback(),
        None => false,
    }
}

fn validate_download_url(raw: &str, field: &str) -> AppResult<Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed != raw {
        return Err(invalid_manifest(format!(
            "{field} must be a URL without surrounding whitespace."
        )));
    }

    let url =
        Url::parse(raw).map_err(|_| invalid_manifest(format!("{field} is not a valid URL.")))?;

    if !url.username().is_empty() || url.password().is_some() {
        return Err(invalid_manifest(format!(
            "{field} must not contain URL credentials."
        )));
    }

    match url.scheme() {
        "https" => {}
        "http" if is_loopback_host(&url) => {}
        "http" => {
            return Err(invalid_manifest(format!(
                "{field} must use https. Plain http is only accepted for localhost."
            )));
        }
        scheme => {
            return Err(invalid_manifest(format!(
                "{field} uses unsupported URL scheme '{scheme}'. Only https is allowed for remote downloads."
            )));
        }
    }

    if url.host_str().is_none() {
        return Err(invalid_manifest(format!("{field} must include a host.")));
    }

    Ok(url)
}

impl ToolManifest {
    /// Validate the manifest and convert it into typed artifacts.
    pub fn validate(self) -> AppResult<ValidatedManifest> {
        if self.schema_version != SUPPORTED_MANIFEST_SCHEMA_VERSION {
            return Err(AppError::validation(
                "unsupported_schema_version",
                format!(
                    "Unsupported manifest schema_version {}. Supported version is {}.",
                    self.schema_version, SUPPORTED_MANIFEST_SCHEMA_VERSION
                ),
            ));
        }

        validate_tool_id(&self.tool_id)?;

        let display_name = self.display_name.trim();
        if display_name.is_empty() || display_name.chars().count() > 128 {
            return Err(invalid_manifest(
                "display_name must not be empty and must be at most 128 characters.",
            ));
        }

        if let Some(description) = &self.description {
            if description.chars().count() > 1024 {
                return Err(invalid_manifest(
                    "description must be at most 1024 characters.",
                ));
            }
        }

        if self.artifacts.is_empty() {
            return Err(invalid_manifest(
                "Manifest must include at least one artifact.",
            ));
        }

        let mut seen = BTreeSet::new();
        let mut artifacts = Vec::with_capacity(self.artifacts.len());
        for (index, artifact) in self.artifacts.into_iter().enumerate() {
            let prefix = format!("artifacts[{index}]");
            if !is_valid_version_string(&artifact.version) {
                return Err(invalid_manifest(format!(
                    "{prefix}.version is not a valid version string: '{}'.",
                    artifact.version
                )));
            }

            let sha256 = Sha256Checksum::parse(&artifact.sha256).map_err(|error| {
                invalid_manifest(format!("{prefix}.sha256: {}", error.message()))
            })?;

            let download_url =
                validate_download_url(&artifact.download_url, &format!("{prefix}.download_url"))?;

            if artifact.size_bytes == Some(0) {
                return Err(invalid_manifest(format!(
                    "{prefix}.size_bytes must be greater than zero when provided."
                )));
            }

            let key = (artifact.version.clone(), artifact.os, artifact.arch);
            if !seen.insert(key) {
                return Err(invalid_manifest(format!(
                    "{prefix} duplicates another artifact for the same version, operating system, and architecture."
                )));
            }

            artifacts.push(ValidatedArtifact {
                version: artifact.version,
                os: artifact.os,
                arch: artifact.arch,
                download_url,
                sha256,
                size_bytes: artifact.size_bytes,
            });
        }

        Ok(ValidatedManifest {
            schema_version: self.schema_version,
            tool_id: self.tool_id,
            display_name: display_name.to_string(),
            description: self.description,
            artifacts,
        })
    }
}

/// Parse and validate a manifest from JSON or TOML.
pub fn parse_manifest(input: &str, format: ManifestFormat) -> AppResult<ValidatedManifest> {
    let manifest: ToolManifest = match format {
        ManifestFormat::Json => serde_json::from_str(input).map_err(|error| {
            AppError::validation(
                "manifest_parse_error",
                format!("Manifest is not valid JSON: {error}"),
            )
        })?,
        ManifestFormat::Toml => toml::from_str(input).map_err(|error| {
            AppError::validation(
                "manifest_parse_error",
                format!("Manifest is not valid TOML: {error}"),
            )
        })?,
    };
    manifest.validate()
}

pub fn parse_manifest_json(input: &str) -> AppResult<ValidatedManifest> {
    parse_manifest(input, ManifestFormat::Json)
}

pub fn parse_manifest_toml(input: &str) -> AppResult<ValidatedManifest> {
    parse_manifest(input, ManifestFormat::Toml)
}

#[cfg(test)]
mod tests {
    use super::{
        parse_manifest_json, parse_manifest_toml, TargetArchitecture, TargetOs, ToolManifest,
        ValidatedManifest, SUPPORTED_MANIFEST_SCHEMA_VERSION,
    };
    use crate::core::error::ErrorCategory;

    const SHA256: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    fn json_manifest() -> String {
        format!(
            r#"{{
                "schema_version": 1,
                "tool_id": "example-jdk",
                "display_name": "Example JDK",
                "description": "Test fixture only.",
                "artifacts": [
                    {{
                        "version": "21.0.4",
                        "os": "linux",
                        "arch": "x86_64",
                        "download_url": "https://example.invalid/example-jdk-21-linux-x64.tar.gz",
                        "sha256": "{SHA256}",
                        "size_bytes": 12345
                    }},
                    {{
                        "version": "21.0.4",
                        "os": "macos",
                        "arch": "aarch64",
                        "download_url": "https://example.invalid/example-jdk-21-macos-arm64.tar.gz",
                        "sha256": "{SHA256}"
                    }}
                ]
            }}"#
        )
    }

    fn toml_manifest() -> String {
        format!(
            r#"
schema_version = 1
tool_id = "example-sdk"
display_name = "Example SDK"
description = "Test fixture only."

[[artifacts]]
version = "35.0.1"
os = "linux"
arch = "x86_64"
download_url = "https://example.invalid/example-sdk-35.zip"
sha256 = "{SHA256}"
size_bytes = 2048
"#
        )
    }

    #[test]
    fn parses_and_validates_json_manifest() {
        let manifest = parse_manifest_json(&json_manifest()).expect("manifest should validate");

        assert_eq!(manifest.schema_version, SUPPORTED_MANIFEST_SCHEMA_VERSION);
        assert_eq!(manifest.tool_id, "example-jdk");
        assert_eq!(manifest.artifacts.len(), 2);
        assert_eq!(manifest.artifacts[0].os, TargetOs::Linux);
        assert_eq!(manifest.artifacts[0].arch, TargetArchitecture::X86_64);
        assert_eq!(manifest.artifacts[0].sha256.as_str(), SHA256);
        assert_eq!(manifest.artifacts[0].size_bytes, Some(12345));
        assert_eq!(
            manifest.artifacts[0].download_url.as_str(),
            "https://example.invalid/example-jdk-21-linux-x64.tar.gz"
        );

        let matching = manifest.artifacts_for(TargetOs::Macos, TargetArchitecture::Aarch64);
        assert_eq!(matching.len(), 1);
        assert!(matching[0].size_bytes.is_none());
    }

    #[test]
    fn parses_and_validates_toml_manifest() {
        let manifest = parse_manifest_toml(&toml_manifest()).expect("manifest should validate");

        assert_eq!(manifest.tool_id, "example-sdk");
        assert_eq!(manifest.artifacts.len(), 1);
        assert_eq!(manifest.artifacts[0].version, "35.0.1");
        assert_eq!(manifest.artifacts[0].os, TargetOs::Linux);
    }

    #[test]
    fn rejects_unsupported_schema_version() {
        let input = json_manifest().replace("\"schema_version\": 1", "\"schema_version\": 2");
        let error = parse_manifest_json(&input).expect_err("schema 2 must be rejected");
        assert_eq!(error.category(), ErrorCategory::Validation);
        assert_eq!(error.code(), "unsupported_schema_version");
    }

    #[test]
    fn rejects_missing_required_fields() {
        let input = json_manifest().replace("\"display_name\": \"Example JDK\",", "");
        let error = parse_manifest_json(&input).expect_err("missing field must fail");
        assert_eq!(error.category(), ErrorCategory::Validation);
        assert_eq!(error.code(), "manifest_parse_error");
        assert!(error.message().contains("display_name"));

        let missing_artifacts = r#"{"schema_version":1,"tool_id":"x","display_name":"X"}"#;
        let error = parse_manifest_json(missing_artifacts).expect_err("missing artifacts");
        assert_eq!(error.code(), "manifest_parse_error");
    }

    #[test]
    fn rejects_invalid_identifiers_and_display_names() {
        for bad in ["", "Upper", "has space", "-leading", "bad/slash"] {
            let input = json_manifest().replace("\"example-jdk\"", &format!("\"{bad}\""));
            let error = parse_manifest_json(&input).expect_err("tool id must be valid");
            assert_eq!(error.code(), "invalid_manifest", "tool id: {bad}");
        }

        let input = json_manifest().replace("\"Example JDK\"", "\"   \"");
        let error = parse_manifest_json(&input).expect_err("display name must not be blank");
        assert_eq!(error.code(), "invalid_manifest");
    }

    #[test]
    fn rejects_invalid_version_strings() {
        for bad in ["", "latest", "1.0 beta", "../1.0", "v"] {
            let input = json_manifest().replace("\"21.0.4\"", &format!("\"{bad}\""));
            let error = parse_manifest_json(&input).expect_err("version must be valid");
            assert_eq!(error.code(), "invalid_manifest", "version: {bad}");
        }
    }

    #[test]
    fn rejects_invalid_download_urls() {
        let cases = [
            "ftp://example.invalid/file.zip",
            "file:///etc/passwd",
            "http://example.invalid/file.zip",
            "https://user:pass@example.invalid/file.zip",
            "not a url",
            " https://example.invalid/file.zip",
        ];
        for bad in cases {
            let input = json_manifest().replace(
                "https://example.invalid/example-jdk-21-linux-x64.tar.gz",
                bad,
            );
            let error = parse_manifest_json(&input).expect_err("URL must be rejected");
            assert_eq!(error.category(), ErrorCategory::Validation, "url: {bad}");
            assert_eq!(error.code(), "invalid_manifest", "url: {bad}");
        }

        let loopback = json_manifest().replace(
            "https://example.invalid/example-jdk-21-linux-x64.tar.gz",
            "http://127.0.0.1:8080/file.tar.gz",
        );
        assert!(parse_manifest_json(&loopback).is_ok());
    }

    #[test]
    fn rejects_invalid_checksum_formats() {
        for bad in ["abc", &"z".repeat(64), &"a".repeat(63)] {
            let input = json_manifest().replace(SHA256, bad);
            let error = parse_manifest_json(&input).expect_err("checksum must be rejected");
            assert_eq!(error.category(), ErrorCategory::Validation);
            assert_eq!(error.code(), "invalid_manifest");
            assert!(error.message().contains("sha256"));
        }
    }

    #[test]
    fn rejects_empty_or_duplicate_artifacts_and_zero_size() {
        let empty = r#"{"schema_version":1,"tool_id":"x","display_name":"X","artifacts":[]}"#;
        let error = parse_manifest_json(empty).expect_err("empty artifacts");
        assert_eq!(error.code(), "invalid_manifest");

        let mut manifest: ToolManifest =
            serde_json::from_str(&json_manifest()).expect("raw manifest");
        manifest.artifacts[1].os = TargetOs::Linux;
        manifest.artifacts[1].arch = TargetArchitecture::X86_64;
        let error = manifest.validate().expect_err("duplicate artifact");
        assert!(error.message().contains("duplicates"));

        let zero_size = json_manifest().replace("\"size_bytes\": 12345", "\"size_bytes\": 0");
        let error = parse_manifest_json(&zero_size).expect_err("zero size");
        assert!(error.message().contains("size_bytes"));
    }

    #[test]
    fn rejects_invalid_target_platform_and_architecture() {
        let bad_os = json_manifest().replace("\"os\": \"linux\"", "\"os\": \"solaris\"");
        let error = parse_manifest_json(&bad_os).expect_err("unsupported os must fail");
        assert_eq!(error.code(), "manifest_parse_error");

        let bad_arch = json_manifest().replace("\"arch\": \"x86_64\"", "\"arch\": \"sparc\"");
        let error = parse_manifest_json(&bad_arch).expect_err("unsupported arch must fail");
        assert_eq!(error.code(), "manifest_parse_error");
    }

    #[test]
    fn rejects_invalid_document_syntax() {
        let json_error = parse_manifest_json("{ not json").expect_err("bad JSON");
        assert_eq!(json_error.code(), "manifest_parse_error");
        assert!(json_error.message().contains("JSON"));

        let toml_error = parse_manifest_toml("schema_version = ").expect_err("bad TOML");
        assert_eq!(toml_error.code(), "manifest_parse_error");
        assert!(toml_error.message().contains("TOML"));
    }

    #[test]
    fn accepts_future_unknown_fields_for_forward_compatibility() {
        let input = json_manifest().replace(
            "\"display_name\": \"Example JDK\",",
            "\"display_name\": \"Example JDK\", \"future_field\": true,",
        );
        let manifest: ValidatedManifest =
            parse_manifest_json(&input).expect("unknown field should be ignored");
        assert_eq!(manifest.tool_id, "example-jdk");
    }
}
