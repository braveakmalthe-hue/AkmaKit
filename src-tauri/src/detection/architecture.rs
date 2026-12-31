/// Normalize common architecture aliases to one stable value.
pub fn normalize_architecture(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "x86_64" | "amd64" | "x64" => "x86_64".to_string(),
        "aarch64" | "arm64" => "aarch64".to_string(),
        "x86" | "i386" | "i586" | "i686" => "x86".to_string(),
        "arm" | "armv7" | "armv7l" => "arm".to_string(),
        other => other.to_string(),
    }
}

/// Report the CPU architecture of the running application.
pub fn current_architecture() -> String {
    normalize_architecture(std::env::consts::ARCH)
}

#[cfg(test)]
mod tests {
    use super::{current_architecture, normalize_architecture};

    #[test]
    fn normalizes_common_architecture_aliases() {
        assert_eq!(normalize_architecture("x86_64"), "x86_64");
        assert_eq!(normalize_architecture("amd64"), "x86_64");
        assert_eq!(normalize_architecture("arm64"), "aarch64");
        assert_eq!(normalize_architecture("aarch64"), "aarch64");
        assert_eq!(normalize_architecture("i686"), "x86");
        assert_eq!(normalize_architecture("riscv64"), "riscv64");
    }

    #[test]
    fn reports_a_non_empty_architecture() {
        assert!(!current_architecture().is_empty());
    }
}
