//! Stage 53: opt-in update metadata verification and crash-report scrubbing.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManifest {
    pub version: String,
    pub notes_fa: String,
    pub notes_en: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
    #[serde(default)]
    pub signed: bool,
}

pub fn version_parts(version: &str) -> Option<(u32, u32, u32)> {
    let clean = version.trim().trim_start_matches('v');
    let mut parts = clean.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn update_available(current: &str, candidate: &str) -> Result<bool, String> {
    let current = version_parts(current).ok_or_else(|| "current version is invalid".to_string())?;
    let candidate =
        version_parts(candidate).ok_or_else(|| "update version is invalid".to_string())?;
    Ok(candidate > current)
}

/// Verifies downloaded bytes against the manifest checksum (never installs silently).
pub fn verify_update_payload(manifest: &UpdateManifest, payload: &[u8]) -> Result<(), String> {
    if manifest.url.trim().is_empty() || !manifest.url.starts_with("https://") {
        return Err("update URL must use HTTPS".to_string());
    }
    if manifest.version.trim().is_empty()
        || manifest.notes_fa.trim().is_empty()
        || manifest.notes_en.trim().is_empty()
    {
        return Err("update manifest is missing version or fa/en changelog".to_string());
    }
    if manifest.size as usize != payload.len() {
        return Err("update size does not match manifest".to_string());
    }
    let digest = Sha256::digest(payload);
    let actual = digest
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    if !actual.eq_ignore_ascii_case(manifest.sha256.trim()) {
        return Err("update checksum verification failed".to_string());
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CrashReport {
    pub app_version: String,
    pub platform: String,
    pub message: String,
    pub stack: String,
    pub logs: Vec<String>,
}

/// Removes user paths, project content and likely secrets before previewing a report.
pub fn scrub_crash_report(report: &CrashReport, project_terms: &[String]) -> CrashReport {
    let scrub = |text: &str| -> String {
        let mut out = text.to_string();
        for term in project_terms {
            let trimmed = term.trim();
            if trimmed.len() >= 3 {
                out = out.replace(trimmed, "[project]");
            }
        }
        let mut cleaned = String::with_capacity(out.len());
        for token in out.split_whitespace() {
            let is_path = token.starts_with('/')
                || token.contains(":\\")
                || token.contains("Users/")
                || token.contains("home/");
            if is_path {
                cleaned.push_str("[path] ");
            } else if token.len() > 12
                && (token.starts_with("sk-")
                    || token.starts_with("ghp_")
                    || token.starts_with("Bearer"))
            {
                cleaned.push_str("[redacted] ");
            } else {
                cleaned.push_str(token);
                cleaned.push(' ');
            }
        }
        cleaned.trim().to_string()
    };
    CrashReport {
        app_version: report.app_version.clone(),
        platform: report.platform.clone(),
        message: scrub(&report.message),
        stack: scrub(&report.stack),
        logs: report.logs.iter().map(|line| scrub(line)).collect(),
    }
}
