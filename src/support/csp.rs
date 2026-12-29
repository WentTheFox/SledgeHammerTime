use std::sync::LazyLock;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use regex::Regex;
use sha2::{Digest, Sha256};

/// Types of script element the browser runs, as opposed to data blocks such as JSON
const EXECUTABLE_SCRIPT_TYPES: [&str; 6] = [
    "",
    "module",
    "text/javascript",
    "application/javascript",
    "text/ecmascript",
    "application/ecmascript",
];

const IMAGE_HOSTS: [&str; 5] = [
    "https://gravatar.com",
    "https://www.gravatar.com",
    "https://seccdn.libravatar.org",
    "https://cdn.discordapp.com",
    "https://crowdin-static.cf-downloads.crowdin.com",
];

static SCRIPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<script\b([^>]*)>(.*?)</script>").expect("a valid pattern"));
static SOURCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bsrc\s*=").expect("a valid pattern"));
static TYPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\btype\s*=\s*["']?([^"'\s>]*)"#).expect("a valid pattern"));

/// The hashes that allow the page's own inline scripts to run, each once and in the order they appear
pub fn inline_script_hashes(html: &str) -> Vec<String> {
    let mut hashes: Vec<String> = Vec::new();

    for script in SCRIPT.captures_iter(html) {
        let (attributes, content) = (&script[1], &script[2]);
        let kind = TYPE
            .captures(attributes)
            .map(|found| found[1].trim().to_lowercase())
            .unwrap_or_default();

        // External scripts are covered by 'self'
        if SOURCE.is_match(attributes) || !EXECUTABLE_SCRIPT_TYPES.contains(&kind.as_str()) || content.trim().is_empty()
        {
            continue;
        }

        let hash = format!("'sha256-{}'", STANDARD.encode(Sha256::digest(content.as_bytes())));
        if !hashes.contains(&hash) {
            hashes.push(hash);
        }
    }

    hashes
}

/// The policy that allows this site, the avatar hosts and the given inline scripts, and nothing else for scripts
pub fn build(script_hashes: &[String], report_uri: &str, extra_image_hosts: &str, form_target: &str) -> String {
    let image_hosts: Vec<&str> = IMAGE_HOSTS
        .into_iter()
        .chain(extra_image_hosts.split_whitespace())
        .collect();

    [
        "default-src 'self'".to_owned(),
        format!("script-src 'self' {}", script_hashes.join(" "))
            .trim_end()
            .to_owned(),
        "script-src-attr 'none'".to_owned(),
        // Components and the markdown preview set style attributes; styles are not where scripts get injected from
        "style-src 'self' 'unsafe-inline' https://fonts.googleapis.com".to_owned(),
        format!("img-src 'self' data: {}", image_hosts.join(" ")),
        "font-src 'self' data: https://fonts.gstatic.com".to_owned(),
        "connect-src 'self'".to_owned(),
        "object-src 'none'".to_owned(),
        "base-uri 'self'".to_owned(),
        format!("form-action 'self' {form_target}").trim_end().to_owned(),
        "frame-ancestors 'self'".to_owned(),
        format!("report-uri {report_uri}"),
        "report-to csp-endpoint".to_owned(),
    ]
    .join("; ")
}

pub fn reporting_endpoints(report_uri: &str) -> String {
    format!("csp-endpoint=\"{report_uri}\"")
}
