//! title_block.rs — `v1.0.3` Update `8/10`: Custom Engineering Firm Title-Block Profile
//! (`docs/PRD.md` FR-5.1).
//!
//! Stores firm identity, pure-vector SVG logo (strictly sanitized against raster `<image>`,
//! `<script>`, and event handlers), project number, client, Engineer of Record, PE/SKA/IPTB
//! license, checker, and a capped revision history table — auto-stamped cleanly across A3
//! pure-vector sheets (`S-000`, `S-099`, `S-100`–`S-122`, `S-200`–`S-205`).

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

/// Maximum revision rows shown inside the compact A3 ISO title-block table.
pub const MAX_TITLE_BLOCK_REVISIONS: usize = 6;

/// Maximum raw SVG logo byte length permitted inside Vault title-block profiles.
pub const MAX_VECTOR_LOGO_BYTES: usize = 16 * 1024;

/// Single revision log entry stamped onto issued engineering sheets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionLogEntry {
    pub rev_code: String,
    pub date_label: String,
    pub description: String,
    pub author: String,
}

/// Customizable office / consultant title-block profile persisted in the local Vault.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitleBlockProfile {
    pub firm_name: String,
    pub firm_tagline: String,
    pub project_number: String,
    pub client_name: String,
    pub engineer_of_record: String,
    pub license_number: String,
    pub checked_by: String,
    pub drawn_by: String,
    pub current_revision: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo_svg_markup: Option<String>,
    #[serde(default)]
    pub revisions: Vec<RevisionLogEntry>,
}

impl Default for TitleBlockProfile {
    fn default() -> Self {
        Self {
            firm_name: "EigenGraph Auto-DED".to_string(),
            firm_tagline: "100% Pure-Vector • IFCX • ISO 128".to_string(),
            project_number: "EG-2026-001".to_string(),
            client_name: "Owner / Client".to_string(),
            engineer_of_record: "Lead Structural Engineer".to_string(),
            license_number: "PE / SKA / IPTB".to_string(),
            checked_by: "QA/QC Checker".to_string(),
            drawn_by: "EigenGraph Auto-DED".to_string(),
            current_revision: "Rev A".to_string(),
            logo_svg_markup: None,
            revisions: vec![RevisionLogEntry {
                rev_code: "Rev A".to_string(),
                date_label: "2026".to_string(),
                description: "Issued for Coordination".to_string(),
                author: "EOR".to_string(),
            }],
        }
    }
}

impl TitleBlockProfile {
    /// Validates and attaches a pure-vector SVG firm logo (0% raster, 0% scripts/event handlers).
    pub fn set_logo_svg(&mut self, raw_svg: &str) -> Result<(), String> {
        let clean = sanitize_vector_logo_svg(raw_svg)?;
        self.logo_svg_markup = Some(clean);
        Ok(())
    }

    /// Removes any custom logo so sheets revert to the crisp vector firm monogram badge.
    pub fn clear_logo_svg(&mut self) {
        self.logo_svg_markup = None;
    }

    /// Appends a revision entry, advances `current_revision`, and keeps the newest
    /// [`MAX_TITLE_BLOCK_REVISIONS`] entries so the A3 title-block box never overflows.
    pub fn push_revision(&mut self, rev_code: &str, description: &str, author: &str) {
        let clean_rev = rev_code.trim();
        if clean_rev.is_empty() {
            return;
        }
        self.current_revision = clean_rev.to_string();
        self.revisions.push(RevisionLogEntry {
            rev_code: clean_rev.to_string(),
            date_label: crate::core::web_bridge::unix_timestamp_label(),
            description: description.trim().to_string(),
            author: author.trim().to_string(),
        });
        if self.revisions.len() > MAX_TITLE_BLOCK_REVISIONS {
            let overflow = self.revisions.len() - MAX_TITLE_BLOCK_REVISIONS;
            self.revisions.drain(0..overflow);
        }
    }

    /// Derives 2–3 uppercase monogram characters from `firm_name` for the fallback vector emblem.
    pub fn monogram_initials(&self) -> String {
        let mut out = String::new();
        for word in self.firm_name.split_whitespace() {
            if let Some(ch) = word.chars().find(|c| c.is_ascii_alphanumeric()) {
                out.push(ch.to_ascii_uppercase());
                if out.len() >= 3 {
                    break;
                }
            }
        }
        if out.is_empty() {
            "EG".to_string()
        } else {
            out
        }
    }

    /// Renders a pure-vector SVG logo box (either sanitized custom SVG or geometric monogram badge).
    pub fn render_logo_badge_svg(&self, x: f64, y: f64, size: f64) -> String {
        if let Some(ref inner) = self.logo_svg_markup {
            return format!(
                r##"<svg x="{x:.1}" y="{y:.1}" width="{size:.1}" height="{size:.1}" viewBox="0 0 100 100">{inner}</svg>"##
            );
        }
        let initials = escape_xml(&self.monogram_initials());
        let cx = x + size * 0.5;
        let cy = y + size * 0.5 + size * 0.12;
        let fs = size * 0.34;
        format!(
            r##"<rect x="{x:.1}" y="{y:.1}" width="{size:.1}" height="{size:.1}" rx="1.6" fill="#0f766e" stroke="#d0ebe1" stroke-width="0.35"/><text x="{cx:.1}" y="{cy:.1}" font-size="{fs:.1}" font-weight="bold" text-anchor="middle" fill="#ffffff">{initials}</text>"##
        )
    }

    /// Parses semicolon-delimited `key=value` updates from `/titleblock-set`.
    /// Supported keys: `firm`, `tagline`, `proj`, `client`, `eor`, `license`, `checker`, `drawn`, `rev`.
    pub fn apply_kv_updates(&mut self, spec: &str) -> Result<usize, String> {
        let mut applied = 0usize;
        for part in spec.split(';') {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                return Err(format!("Expected key=value pair, got '{trimmed}'"));
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if val.is_empty() {
                continue;
            }
            match key.as_str() {
                "firm" | "company" => self.firm_name = val.to_string(),
                "tagline" | "sub" => self.firm_tagline = val.to_string(),
                "proj" | "project" | "no" | "project_no" => self.project_number = val.to_string(),
                "client" | "owner" => self.client_name = val.to_string(),
                "eor" | "engineer" => self.engineer_of_record = val.to_string(),
                "license" | "pe" | "ska" | "iptb" => self.license_number = val.to_string(),
                "checker" | "checked" | "qa" => self.checked_by = val.to_string(),
                "drawn" | "drafter" => self.drawn_by = val.to_string(),
                "rev" | "revision" => self.current_revision = val.to_string(),
                other => return Err(format!("Unknown title-block field '{other}'")),
            }
            applied += 1;
        }
        Ok(applied)
    }

    /// Formats a concise single-line summary for `/titleblock`.
    pub fn format_badge(&self) -> String {
        format!(
            "TitleBlock[{}] · Proj:{} · EOR:{} ({}) · Chk:{} · {} · Revs:{} · Logo:{}",
            self.firm_name,
            self.project_number,
            self.engineer_of_record,
            self.license_number,
            self.checked_by,
            self.current_revision,
            self.revisions.len(),
            if self.logo_svg_markup.is_some() {
                "CustomSVG"
            } else {
                "Monogram"
            }
        )
    }

    /// Injects custom firm header identity into an existing pure-vector calculation sheet SVG
    /// (`S-000`, `S-099`, `S-100`–`S-122`) while preserving 0% raster and SHA-256 structure.
    pub fn stamp_vector_sheet_svg(&self, raw_svg: &str) -> String {
        let mut out = raw_svg.to_string();
        let firm_esc = escape_xml(&self.firm_name);
        let lic_line = escape_xml(&format!(
            "{} · Proj {} · EOR: {} ({}) · Chk: {}",
            self.firm_name,
            self.project_number,
            self.engineer_of_record,
            self.license_number,
            self.checked_by
        ));
        if out.contains("EIGENGRAPH COMPUTATIONAL PLATFORM") {
            out = out.replace("EIGENGRAPH COMPUTATIONAL PLATFORM", &firm_esc.to_ascii_uppercase());
        }
        if out.contains("</svg>") {
            let stamp = format!(
                r##"  <text x="20" y="1110" font-size="8.2" font-family="monospace" fill="#475569">STAMP: {lic_line} · {rev}</text>
</svg>"##,
                rev = escape_xml(&self.current_revision),
            );
            if let Some(pos) = out.rfind("</svg>") {
                out.replace_range(pos.., &stamp);
            }
        }
        out
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize TitleBlockProfile: {e}"))
    }

    pub fn from_json(raw: &str) -> Result<Self, String> {
        let mut profile: Self = serde_json::from_str(raw)
            .map_err(|e| format!("Failed to parse TitleBlockProfile: {e}"))?;
        if let Some(ref logo) = profile.logo_svg_markup {
            profile.logo_svg_markup = Some(sanitize_vector_logo_svg(logo)?);
        }
        Ok(profile)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to_disk_at(&self, path: &std::path::Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let json = self.to_json()?;
        std::fs::write(path, json).map_err(|e| format!("Failed to write title block: {e}"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_disk_at(path: &std::path::Path) -> Option<Self> {
        let raw = std::fs::read_to_string(path).ok()?;
        Self::from_json(&raw).ok()
    }
}

/// Strictly validates pure-vector SVG logo markup, blocking raster pixels and active script content.
pub fn sanitize_vector_logo_svg(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Logo SVG markup is empty.".to_string());
    }
    if trimmed.len() > MAX_VECTOR_LOGO_BYTES {
        return Err(format!(
            "Logo SVG exceeds {} KB pure-vector budget.",
            MAX_VECTOR_LOGO_BYTES / 1024
        ));
    }
    let lower = trimmed.to_ascii_lowercase();
    for forbidden in [
        "<script",
        "<image",
        "<iframe",
        "<object",
        "<embed",
        "<foreignobject",
        "javascript:",
        "data:image/",
        "onload=",
        "onclick=",
        "onerror=",
        "onmouseover=",
    ] {
        if lower.contains(forbidden) {
            return Err(format!(
                "Rejected logo SVG: forbidden construct '{forbidden}' (strict 0% raster & XSS policy)."
            ));
        }
    }
    if !lower.contains("<path")
        && !lower.contains("<circle")
        && !lower.contains("<rect")
        && !lower.contains("<polygon")
        && !lower.contains("<polyline")
        && !lower.contains("<line")
    {
        return Err("Logo SVG must contain at least one pure-vector primitive (<path>, <rect>, <circle>, <polygon>).".to_string());
    }
    // Strip outer <svg ...>...</svg> wrapper if provided so embedding inside title block stays nested cleanly.
    let inner = if let (Some(start_gt), Some(end_tag)) = (trimmed.find('>'), lower.rfind("</svg>")) {
        if lower.starts_with("<svg") && end_tag > start_gt {
            trimmed[start_gt + 1..end_tag].trim()
        } else {
            trimmed
        }
    } else {
        trimmed
    };
    if inner.is_empty() {
        return Err("Logo SVG inner content is empty.".to_string());
    }
    Ok(inner.to_string())
}

pub(crate) fn escape_xml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Renders compact revision history rows inside an ISO A3 title block (`y_start..y_end`).
pub(crate) fn append_revision_log_rows_svg(
    svg: &mut String,
    bx: f64,
    y_start: f64,
    revisions: &[RevisionLogEntry],
) {
    let _ = writeln!(
        svg,
        r##"  <line x1="{bx:.1}" y1="{y_start:.1}" x2="408.0" y2="{y_start:.1}" stroke="#334155" stroke-width="0.25"/>
  <text x="{:.1}" y="{:.1}" font-size="2.2" font-weight="bold" fill="#0f172a">REVISION HISTORY</text>"##,
        bx + 3.0,
        y_start + 4.0,
    );
    let mut ry = y_start + 8.0;
    for entry in revisions.iter().rev().take(4) {
        let desc: String = entry.description.chars().take(28).collect();
        let _ = writeln!(
            svg,
            r##"  <text x="{:.1}" y="{ry:.1}" font-size="1.8" font-weight="bold" fill="#0284c7">{}</text>
  <text x="{:.1}" y="{ry:.1}" font-size="1.8" fill="#334155">{}</text>
  <text x="405.5" y="{ry:.1}" font-size="1.7" text-anchor="end" fill="#64748b">{}</text>"##,
            bx + 3.0,
            escape_xml(&entry.rev_code),
            bx + 15.0,
            escape_xml(&desc),
            escape_xml(&entry.author),
        );
        ry += 3.8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_block_profile_sanitizes_svg_logo_and_blocks_raster_or_scripts() {
        let mut tb = TitleBlockProfile::default();
        assert!(tb.set_logo_svg(r##"<svg viewBox="0 0 100 100"><path d="M10 90 L50 10 L90 90 Z" fill="#0f766e"/></svg>"##).is_ok());
        assert!(tb.logo_svg_markup.as_deref().unwrap().contains("<path"));
        assert!(!tb.logo_svg_markup.as_deref().unwrap().contains("<svg"));

        assert!(tb.set_logo_svg(r#"<svg><script>alert(1)</script><path d="M0 0 L1 1"/></svg>"#).is_err());
        assert!(tb.set_logo_svg(r#"<svg><image href="data:image/png;base64,abc"/></svg>"#).is_err());
        assert!(tb.set_logo_svg(r#"<svg><rect onclick="evil()" width="10" height="10"/></svg>"#).is_err());
        assert!(tb.set_logo_svg("plain text").is_err());
    }

    #[test]
    fn title_block_kv_updates_revision_cap_and_json_roundtrip() {
        let mut tb = TitleBlockProfile::default();
        let n = tb
            .apply_kv_updates("firm=Nusantara Structural; proj=NS-2026-88; eor=Ir. Budi Santoso; license=SKA-Madya-12345; checker=Ir. Siti; client=PT Kota Baru")
            .unwrap();
        assert_eq!(n, 6);
        assert_eq!(tb.monogram_initials(), "NS");
        assert!(tb.format_badge().contains("SKA-Madya-12345"));

        for i in 1..=8 {
            tb.push_revision(&format!("Rev {i}"), &format!("Issue #{i}"), "BS");
        }
        assert_eq!(tb.revisions.len(), MAX_TITLE_BLOCK_REVISIONS);
        assert_eq!(tb.current_revision, "Rev 8");

        let json = tb.to_json().unwrap();
        let back = TitleBlockProfile::from_json(&json).unwrap();
        assert_eq!(back, tb);

        let stamped = tb.stamp_vector_sheet_svg("<svg><text>EIGENGRAPH COMPUTATIONAL PLATFORM</text></svg>");
        assert!(stamped.contains("NUSANTARA STRUCTURAL"));
        assert!(stamped.contains("SKA-Madya-12345"));
    }
}
