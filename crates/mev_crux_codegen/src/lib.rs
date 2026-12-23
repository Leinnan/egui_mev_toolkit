//! Shared post-processing for Crux `facet_typegen` Swift/Kotlin packages.
//!
//! Unifies the codegen steps duplicated across Apple Crux clients:
//! - Retrying directory cleanup when Xcode's indexer briefly holds `.build`
//! - Guarding or backtick-escaping Swift keyword enum variants
//! - Installing canonical zero-copy `Serde` overrides (`Data` + `withData` pinning)
//! - Reserving array decode capacity (capped to avoid hostile-length OOM)
//! - Enabling `-O` on the generated `Serde` SwiftPM target
//! - Emitting `[Request].bincodeDeserialize` helpers (both `[UInt8]` and `Data`)
//! - Computing deterministic FNV-1a 64-bit schema fingerprints for Swift, Kotlin, and Rust

use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use crux_core::type_generation::facet::{CodeGenerator, Config};

pub use mev_crux::fnv1a_hex;

/// Canonical zero-copy Swift `Serde` override sources bundled with this crate.
pub const SWIFT_SERDE_FILES: &[(&str, &str)] = &[
    (
        "BinaryDeserializer.swift",
        include_str!("../assets/swift/Serde/BinaryDeserializer.swift"),
    ),
    (
        "BinarySerializer.swift",
        include_str!("../assets/swift/Serde/BinarySerializer.swift"),
    ),
    (
        "BincodeDeserializer.swift",
        include_str!("../assets/swift/Serde/BincodeDeserializer.swift"),
    ),
    (
        "BincodeSerializer.swift",
        include_str!("../assets/swift/Serde/BincodeSerializer.swift"),
    ),
];

/// Swift reserved words that produce invalid unescaped enum cases.
const SWIFT_KEYWORDS: &[&str] = &[
    "switch",
    "default",
    "case",
    "in",
    "is",
    "self",
    "class",
    "struct",
    "protocol",
    "internal",
    "func",
    "let",
    "var",
    "return",
    "import",
    "repeat",
    "where",
    "operator",
    "extension",
    "init",
    "deinit",
    "subscript",
    "throw",
    "throws",
    "try",
    "catch",
    "guard",
    "defer",
    "do",
    "else",
    "if",
    "for",
    "while",
    "break",
    "continue",
    "fallthrough",
    "public",
    "private",
    "static",
    "enum",
    "typealias",
    "associatedtype",
    "inout",
    "nil",
    "true",
    "false",
    "super",
    "Self",
    "Type",
    "Any",
];

/// How to handle generated Swift enum cases matching Swift reserved keywords.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordPolicy {
    /// Fail codegen with an error so the Rust variant is renamed.
    Error,
    /// Escape matching variants with backticks (e.g. `` case `internal` ``).
    EscapeBackticks,
}

/// Result returned by [`SwiftCodegen::run`].
#[derive(Debug, Clone)]
pub struct CodegenOutput {
    /// Path to the generated Swift package directory.
    pub package_dir: PathBuf,
    /// FNV-1a 64-bit hex fingerprint of the generated Swift sources.
    pub fingerprint: String,
}

/// Builder configuring Crux facet Swift (and optional Kotlin) code generation.
#[derive(Debug, Clone)]
pub struct SwiftCodegen {
    package_name: String,
    output_dir: PathBuf,
    keyword_policy: KeywordPolicy,
    emit_requests_extension: bool,
    install_zero_copy_serde: bool,
    reserve_array_capacity: bool,
    optimize_serde_target: bool,
    clean_before_generate: bool,
    fingerprint_txt: Option<PathBuf>,
    kotlin_fingerprint: Option<(PathBuf, String)>,
}

impl SwiftCodegen {
    /// Create a new configuration for generating Swift package `package_name`
    /// under `output_dir/<package_name>`.
    #[must_use]
    pub fn new(package_name: impl Into<String>, output_dir: impl Into<PathBuf>) -> Self {
        Self {
            package_name: package_name.into(),
            output_dir: output_dir.into(),
            keyword_policy: KeywordPolicy::Error,
            emit_requests_extension: false,
            install_zero_copy_serde: true,
            reserve_array_capacity: true,
            optimize_serde_target: true,
            clean_before_generate: false,
            fingerprint_txt: None,
            kotlin_fingerprint: None,
        }
    }

    /// Choose whether Swift keyword enum cases fail codegen or get backtick-escaped.
    #[must_use]
    pub fn keyword_policy(mut self, policy: KeywordPolicy) -> Self {
        self.keyword_policy = policy;
        self
    }

    /// Emit `Requests.swift` adding `[Request].bincodeDeserialize(input:)` and `data:` helpers.
    #[must_use]
    pub fn emit_requests_extension(mut self, enabled: bool) -> Self {
        self.emit_requests_extension = enabled;
        self
    }

    /// Overwrite `Sources/Serde/*.swift` with the bundled zero-copy `Data` + `withData` overrides.
    #[must_use]
    pub fn install_zero_copy_serde(mut self, enabled: bool) -> Self {
        self.install_zero_copy_serde = enabled;
        self
    }

    /// Patch `deserializeArray` to reserve capacity up to 4096 elements.
    #[must_use]
    pub fn reserve_array_capacity(mut self, enabled: bool) -> Self {
        self.reserve_array_capacity = enabled;
        self
    }

    /// Add `swiftSettings: [.unsafeFlags(["-O"])]` to the generated `Serde` target.
    #[must_use]
    pub fn optimize_serde_target(mut self, enabled: bool) -> Self {
        self.optimize_serde_target = enabled;
        self
    }

    /// Remove an existing `<output_dir>/<package_name>` directory before regenerating.
    #[must_use]
    pub fn clean_before_generate(mut self, enabled: bool) -> Self {
        self.clean_before_generate = enabled;
        self
    }

    /// Write the computed fingerprint to a plain text file for `include_str!` in Rust.
    #[must_use]
    pub fn fingerprint_txt(mut self, path: impl Into<PathBuf>) -> Self {
        self.fingerprint_txt = Some(path.into());
        self
    }

    /// Also emit `SharedTypesSchema.kt` at `path` under Kotlin package `kotlin_package`.
    #[must_use]
    pub fn kotlin_fingerprint(
        mut self,
        path: impl Into<PathBuf>,
        kotlin_package: impl Into<String>,
    ) -> Self {
        self.kotlin_fingerprint = Some((path.into(), kotlin_package.into()));
        self
    }

    /// Run Swift generation, post-processing, keyword checking, and fingerprinting.
    pub fn run(&self, generator: &CodeGenerator) -> Result<CodegenOutput> {
        let package_dir = self.output_dir.join(&self.package_name);
        if self.clean_before_generate && package_dir.exists() {
            remove_dir_with_retry(&package_dir)?;
        }

        generator
            .swift(&Config::builder(&self.package_name, &self.output_dir).build())
            .context("facet Swift codegen failed")?;

        if self.install_zero_copy_serde {
            install_serde_overrides(&package_dir)?;
        }
        if self.optimize_serde_target {
            patch_serde_optimization(&package_dir)?;
        }
        if self.emit_requests_extension {
            emit_swift_requests_extension(&package_dir, &self.package_name)?;
        }

        let main_swift = package_dir
            .join("Sources")
            .join(&self.package_name)
            .join(format!("{}.swift", self.package_name));
        if main_swift.exists() {
            let mut content = std::fs::read_to_string(&main_swift)?;
            if self.reserve_array_capacity {
                content = patch_reserve_array_capacity(content)?;
            }
            content = apply_keyword_policy(content, self.keyword_policy)?;
            std::fs::write(&main_swift, content)?;
        }

        let fingerprint = fingerprint_swift_package(&package_dir)?;
        emit_swift_fingerprint(&package_dir, &self.package_name, &fingerprint)?;
        if let Some(txt_path) = &self.fingerprint_txt {
            if let Some(parent) = txt_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(txt_path, &fingerprint)?;
        }
        if let Some((kt_path, kt_package)) = &self.kotlin_fingerprint {
            emit_kotlin_fingerprint(kt_path, kt_package, &fingerprint)?;
        }

        Ok(CodegenOutput {
            package_dir,
            fingerprint,
        })
    }
}

/// Remove a directory tree, retrying briefly when Xcode's indexer holds `.build` open.
pub fn remove_dir_with_retry(path: &Path) -> Result<()> {
    for attempt in 1..=5u32 {
        match std::fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::DirectoryNotEmpty => {
                thread::sleep(Duration::from_millis(u64::from(attempt) * 250));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => {
                return Err(error).with_context(|| format!("failed to remove {}", path.display()));
            }
        }
    }
    bail!(
        "failed to clean {} after retries (Xcode indexing may still hold it)",
        path.display()
    );
}

/// Copy the canonical zero-copy Swift `Serde` files into `<package_dir>/Sources/Serde`.
pub fn install_serde_overrides(package_dir: &Path) -> Result<()> {
    let serde_dir = package_dir.join("Sources/Serde");
    std::fs::create_dir_all(&serde_dir)?;
    for (name, contents) in SWIFT_SERDE_FILES {
        std::fs::write(serde_dir.join(name), contents)
            .with_context(|| format!("failed to install Serde override {name}"))?;
    }
    Ok(())
}

/// Add `-O` optimization flags to the generated `Serde` target in `Package.swift`.
pub fn patch_serde_optimization(package_dir: &Path) -> Result<()> {
    let manifest = package_dir.join("Package.swift");
    if !manifest.exists() {
        return Ok(());
    }
    let source = std::fs::read_to_string(&manifest)?;
    if source.contains("unsafeFlags([\"-O\"])") {
        return Ok(());
    }
    let needle = "name: \"Serde\",\n            dependencies: []\n        ),";
    let replacement = "name: \"Serde\",\n            dependencies: [],\n            swiftSettings: [.unsafeFlags([\"-O\"])]\n        ),";
    if source.contains(needle) {
        std::fs::write(&manifest, source.replacen(needle, replacement, 1))?;
    }
    Ok(())
}

/// Patch the generated `deserializeArray` helper to reserve capacity up to 4096.
pub fn patch_reserve_array_capacity(generated: String) -> Result<String> {
    let grows = "    let length = try deserializer.deserialize_len()\n    var obj: [T] = []\n    for _ in 0..<length {\n        obj.append(try deserializeElement(deserializer))\n    }\n    return obj\n";
    if generated.contains("obj.reserveCapacity(min(length, 4096))") || !generated.contains(grows) {
        return Ok(generated);
    }
    let reserves = "    let length = try deserializer.deserialize_len()\n    var obj: [T] = []\n    // A corrupt length must not reserve gigabytes; real arrays grow past this.\n    obj.reserveCapacity(min(length, 4096))\n    for _ in 0..<length {\n        obj.append(try deserializeElement(deserializer))\n    }\n    return obj\n";
    Ok(generated.replacen(grows, reserves, 1))
}

/// Check or escape Swift keyword enum variants in generated Swift code.
pub fn apply_keyword_policy(source: String, policy: KeywordPolicy) -> Result<String> {
    match policy {
        KeywordPolicy::Error => {
            for kw in SWIFT_KEYWORDS {
                for suffix in ["(", "\n"] {
                    let bad = format!("    case {kw}{suffix}");
                    ensure!(
                        !source.contains(&bad),
                        "generated Swift uses reserved keyword `{kw}` as an enum case; rename the Rust variant"
                    );
                }
            }
            Ok(source)
        }
        KeywordPolicy::EscapeBackticks => {
            let mut out = source;
            for kw in SWIFT_KEYWORDS {
                out = out
                    .replace(
                        &format!("\n    case {kw}\n"),
                        &format!("\n    case `{kw}`\n"),
                    )
                    .replace(&format!("\n    case {kw}("), &format!("\n    case `{kw}`("))
                    .replace(&format!("case .{kw}:"), &format!("case .`{kw}`:"))
                    .replace(&format!("case .{kw}("), &format!("case .`{kw}`("));
                out = replace_dot_keyword_whole_word(&out, "return .", kw);
            }
            Ok(out)
        }
    }
}

fn replace_dot_keyword_whole_word(source: &str, prefix: &str, kw: &str) -> String {
    let needle = format!("{prefix}{kw}");
    let bytes = source.as_bytes();
    let needle_bytes = needle.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while let Some(rel) = source[i..].find(&needle) {
        let start = i + rel;
        let end = start + needle_bytes.len();
        out.push_str(&source[i..start]);
        let next_is_ident =
            end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if next_is_ident {
            out.push_str(&needle);
        } else {
            out.push_str(prefix);
            out.push('`');
            out.push_str(kw);
            out.push('`');
        }
        i = end;
    }
    out.push_str(&source[i..]);
    out
}

/// Compute a deterministic FNV-1a 64-bit hex hash across all Swift files in a
/// generated package (excluding `SchemaFingerprint.swift`).
pub fn fingerprint_swift_package(package_dir: &Path) -> Result<String> {
    let mut files = Vec::new();
    collect_swift_sources(package_dir, &mut files)?;
    files.sort();
    let mut bytes = Vec::new();
    for file in files {
        bytes.extend_from_slice(&std::fs::read(&file)?);
    }
    Ok(fnv1a_hex(&bytes))
}

fn collect_swift_sources(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_swift_sources(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "swift")
            && !path.ends_with("SchemaFingerprint.swift")
        {
            out.push(path);
        }
    }
    Ok(())
}

fn emit_swift_requests_extension(package_dir: &Path, package_name: &str) -> Result<()> {
    let target = package_dir.join("Sources").join(package_name);
    std::fs::create_dir_all(&target)?;
    let contents = "\
// Generated by mev_crux_codegen — do not edit.
import Foundation
import Serde

extension [Request] {
    public static func bincodeDeserialize(input: [UInt8]) throws -> [Request] {
        try bincodeDeserialize(data: Data(input))
    }

    public static func bincodeDeserialize(data: Data) throws -> [Request] {
        try BincodeDeserializer.withData(data) { deserializer in
            try deserializer.increase_container_depth()
            let length = try deserializer.deserialize_len()
            var requests: [Request] = []
            requests.reserveCapacity(Swift.min(length, 4096))
            for _ in 0..<length {
                requests.append(try Request.deserialize(deserializer: deserializer))
            }
            deserializer.decrease_container_depth()
            return requests
        }
    }
}
";
    std::fs::write(target.join("Requests.swift"), contents)?;
    Ok(())
}

fn emit_swift_fingerprint(package_dir: &Path, package_name: &str, fingerprint: &str) -> Result<()> {
    let target = package_dir.join("Sources").join(package_name);
    std::fs::create_dir_all(&target)?;
    let contents = format!(
        "// Generated by mev_crux_codegen — do not edit.\n\n\
         public enum {package_name}Schema {{\n\
             public static let fingerprint = \"{fingerprint}\"\n\
         }}\n"
    );
    std::fs::write(target.join("SchemaFingerprint.swift"), contents)?;
    Ok(())
}

fn emit_kotlin_fingerprint(path: &Path, package: &str, fingerprint: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let contents = format!(
        "// Generated by mev_crux_codegen — do not edit.\n\
         package {package}\n\n\
         public object SharedTypesSchema {{\n\
             public const val FINGERPRINT: String = \"{fingerprint}\"\n\
         }}\n"
    );
    std::fs::write(path, contents)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_policy_rejects_or_escapes() {
        let sample = "public enum Problem {\n    case internal\n    case other\n}\n";
        assert!(apply_keyword_policy(sample.to_owned(), KeywordPolicy::Error).is_err());
        let escaped =
            apply_keyword_policy(sample.to_owned(), KeywordPolicy::EscapeBackticks).unwrap();
        assert!(escaped.contains("case `internal`"));
        assert!(escaped.contains("case other"));
    }

    #[test]
    fn keyword_policy_escape_respects_word_boundaries() {
        let sample = "\
            return .documents\n\
            return .downloads\n\
            return .invalidSettings\n\
            return .internal\n\
            return .in\n\
            return .do\n";
        let escaped =
            apply_keyword_policy(sample.to_owned(), KeywordPolicy::EscapeBackticks).unwrap();
        assert!(escaped.contains("return .documents\n"));
        assert!(escaped.contains("return .downloads\n"));
        assert!(escaped.contains("return .invalidSettings\n"));
        assert!(escaped.contains("return .`internal`\n"));
        assert!(escaped.contains("return .`in`\n"));
        assert!(escaped.contains("return .`do`\n"));
    }

    #[test]
    fn reserve_capacity_patch_is_idempotent() {
        let input = "func deserializeArray<T>() {\n    let length = try deserializer.deserialize_len()\n    var obj: [T] = []\n    for _ in 0..<length {\n        obj.append(try deserializeElement(deserializer))\n    }\n    return obj\n}\n";
        let once = patch_reserve_array_capacity(input.to_owned()).unwrap();
        assert!(once.contains("obj.reserveCapacity(min(length, 4096))"));
        let twice = patch_reserve_array_capacity(once.clone()).unwrap();
        assert_eq!(once, twice);
    }

    #[test]
    fn bundled_serde_overrides_include_zero_copy_with_data() {
        assert_eq!(SWIFT_SERDE_FILES.len(), 4);
        let bincode = SWIFT_SERDE_FILES
            .iter()
            .find(|(name, _)| *name == "BincodeDeserializer.swift")
            .unwrap()
            .1;
        assert!(bincode.contains("public static func withData"));
    }
}
