//! tabular_exports.rs — `v1.0.3` Update `9/10`: RFC-4180 Structured CSV & JSON Exports
//! (5D BOQ/RAB Quantity Take-Off, Member Design Summary, 3D BCF/Clash Issue Register) and
//! Print-to-PDF A3 Binder toolbar injection.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::core::bim::BimProject;
use crate::core::ifcx::IfcxReviewPinBcf;
use crate::models::StructuralMember;

/// Escapes one text field per RFC-4180 (doubles embedded quotes, quotes delimiters/newlines)
/// while guarding spreadsheet formula injection (`=`, `+`, `@` prefixes on text fields).
pub fn csv_escape_field(raw: &str) -> String {
    let trimmed = raw.trim_start();
    let needs_formula_guard = trimmed.starts_with('=')
        || trimmed.starts_with('@')
        || (trimmed.starts_with('+') && trimmed.parse::<f64>().is_err())
        || (trimmed.starts_with('-') && trimmed.parse::<f64>().is_err());
    let mut val = if needs_formula_guard {
        format!("'{raw}")
    } else {
        raw.to_string()
    };
    let must_quote = val.contains(',') || val.contains('"') || val.contains('\n') || val.contains('\r');
    if must_quote {
        val = val.replace('"', "\"\"");
        format!("\"{val}\"")
    } else {
        val
    }
}

/// One quantity take-off row in the 5D BOQ / RAB engineering summary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoqLineItem {
    pub wbs_code: String,
    pub discipline: String,
    pub item_description: String,
    pub unit: String,
    pub quantity: f64,
    pub unit_rate_idr: f64,
    pub subtotal_idr: f64,
    pub carbon_kgco2e: f64,
}

/// Complete 5D BOQ / RAB report derived directly from active `BimProject` geometry.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BoqRabReport {
    pub project_name: String,
    pub items: Vec<BoqLineItem>,
    pub total_cost_idr: f64,
    pub total_carbon_kgco2e: f64,
}

/// Computes a deterministic 5D BOQ / RAB quantity take-off directly from `BimProject`.
pub fn compute_boq_rab_report(project: &BimProject) -> BoqRabReport {
    let lvl_elev = |id: usize| -> f64 {
        project
            .levels
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.elevation_mm * 1e-3)
            .unwrap_or(0.0)
    };

    let mut conc_ftg_m3 = 0.0;
    for f in &project.footings {
        conc_ftg_m3 += (f.width_mm * 1e-3) * (f.length_mm * 1e-3) * (f.thickness_mm * 1e-3);
    }

    let mut conc_col_m3 = 0.0;
    let mut steel_wf_kg = 0.0;
    for c in &project.columns {
        let h = (lvl_elev(c.top_level_id) - lvl_elev(c.base_level_id)).max(1.0);
        let area = if c.is_round {
            std::f64::consts::FRAC_PI_4 * (c.width_mm * 1e-3).powi(2)
        } else {
            (c.width_mm * 1e-3) * (c.depth_mm * 1e-3)
        };
        if c.is_wf_profile {
            steel_wf_kg += area * 0.14 * h * 7850.0;
        } else {
            conc_col_m3 += area * h;
        }
    }

    let mut conc_beam_m3 = 0.0;
    for r in &project.runs {
        let len_m = r.length_mm(0.0) * 1e-3;
        let area = (r.width_mm * 1e-3) * (r.depth_mm * 1e-3);
        if r.is_wf_profile {
            steel_wf_kg += area * 0.14 * len_m * 7850.0;
        } else {
            conc_beam_m3 += area * len_m;
        }
    }

    let mut conc_wall_m3 = 0.0;
    let mut masonry_m2 = 0.0;
    for w in &project.walls {
        let len_m = w.length_mm() * 1e-3;
        let z0 = lvl_elev(w.base_level_id);
        let h = w
            .top_level_id
            .map(|lid| (lvl_elev(lid) - z0).max(0.5))
            .unwrap_or(w.unconnected_height_mm * 1e-3);
        let open_area: f64 = w
            .openings
            .iter()
            .map(|o| (o.width_mm * 1e-3) * (o.height_mm * 1e-3))
            .sum();
        let net_area = (len_m * h - open_area).max(0.0);
        if w.is_structural {
            conc_wall_m3 += net_area * (w.thickness_mm * 1e-3);
        } else {
            masonry_m2 += net_area;
        }
    }

    let mut conc_slab_m3 = 0.0;
    for s in &project.slabs {
        conc_slab_m3 += s.net_area_m2() * (s.thickness_mm * 1e-3);
    }

    let total_rc_m3 = conc_ftg_m3 + conc_col_m3 + conc_beam_m3 + conc_wall_m3 + conc_slab_m3;
    let rebar_est_kg = total_rc_m3 * 125.0;
    let formwork_est_m2 = total_rc_m3 * 6.8;

    let mut items = Vec::new();
    let mut add = |code: &str, disc: &str, desc: &str, unit: &str, qty: f64, rate: f64, co2_per: f64| {
        if qty <= 1e-6 {
            return;
        }
        items.push(BoqLineItem {
            wbs_code: code.to_string(),
            discipline: disc.to_string(),
            item_description: desc.to_string(),
            unit: unit.to_string(),
            quantity: qty,
            unit_rate_idr: rate,
            subtotal_idr: qty * rate,
            carbon_kgco2e: qty * co2_per,
        });
    };

    add("03.10", "Substructure", "Structural Concrete — Pad Footings & Pile Caps", "m3", conc_ftg_m3, 1_450_000.0, 290.0);
    add("03.20", "Superstructure", "Structural Concrete — Columns (K-Series)", "m3", conc_col_m3, 1_650_000.0, 310.0);
    add("03.30", "Superstructure", "Structural Concrete — Beams & Girders", "m3", conc_beam_m3, 1_600_000.0, 310.0);
    add("03.40", "Lateral Core", "Structural Concrete — Shear & Core Walls", "m3", conc_wall_m3, 1_700_000.0, 320.0);
    add("03.50", "Superstructure", "Structural Concrete — Floor & Roof Slabs", "m3", conc_slab_m3, 1_520_000.0, 295.0);
    add("03.60", "Reinforcement", "Deformed Rebar (SNI 2052, est. 125 kg/m3)", "kg", rebar_est_kg, 17_500.0, 1.85);
    add("03.70", "Formwork", "Phenolic / Timber Formwork (est. 6.8 m2/m3)", "m2", formwork_est_m2, 245_000.0, 8.5);
    add("05.10", "Structural Steel", "Wide-Flange / Portal Steel Sections", "kg", steel_wf_kg, 42_000.0, 2.05);
    add("04.10", "Architecture", "Non-Structural Masonry / Partition Walls (net)", "m2", masonry_m2, 295_000.0, 38.0);

    let total_cost_idr = items.iter().map(|i| i.subtotal_idr).sum();
    let total_carbon_kgco2e = items.iter().map(|i| i.carbon_kgco2e).sum();

    BoqRabReport {
        project_name: project.project_name.clone(),
        items,
        total_cost_idr,
        total_carbon_kgco2e,
    }
}

/// Exports a 5D BOQ / RAB report to RFC-4180 CSV format.
pub fn export_boq_rab_csv(report: &BoqRabReport) -> String {
    let mut csv = String::from(
        "WBS,Discipline,Description,Unit,Quantity,UnitRate_IDR,Subtotal_IDR,Carbon_kgCO2e\r\n",
    );
    for item in &report.items {
        let _ = write!(
            csv,
            "{},{},{},{},{:.2},{:.0},{:.0},{:.1}\r\n",
            csv_escape_field(&item.wbs_code),
            csv_escape_field(&item.discipline),
            csv_escape_field(&item.item_description),
            csv_escape_field(&item.unit),
            item.quantity,
            item.unit_rate_idr,
            item.subtotal_idr,
            item.carbon_kgco2e,
        );
    }
    let _ = write!(
        csv,
        "TOTAL,ALL,Project Total Estimate,LS,1.00,{:.0},{:.0},{:.1}\r\n",
        report.total_cost_idr, report.total_cost_idr, report.total_carbon_kgco2e,
    );
    csv
}

/// Exports a 5D BOQ / RAB report to typed pretty-printed JSON.
pub fn export_boq_rab_json(report: &BoqRabReport) -> Result<String, String> {
    serde_json::to_string_pretty(report).map_err(|e| format!("BOQ JSON export failed: {e}"))
}

/// Exports live Member Design Summary rows directly from `&[StructuralMember]` to RFC-4180 CSV.
pub fn export_member_design_csv(members: &[StructuralMember]) -> String {
    let mut csv = String::from(
        "ID,Name,Section,AxialForce_kN,Capacity_kN,MomentMy_kNm,MomentMz_kNm,ShearVy_kN,Utilization,DCR_Interaction,EigenGate_ARI,SVD_Margin,Status\r\n",
    );
    for m in members {
        let dcr = m.utilization.max(m.dcr_interaction);
        let status = if !m.is_active {
            "INACTIVE"
        } else if dcr > 1.0 {
            "FAIL"
        } else if dcr > 0.85 {
            "WARN"
        } else {
            "PASS"
        };
        let _ = write!(
            csv,
            "{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.4},{:.4},{:.4},{:.4},{status}\r\n",
            m.id,
            csv_escape_field(&m.name),
            csv_escape_field(&m.section),
            m.force_kn,
            m.capacity_kn,
            m.moment_my_knm,
            m.moment_mz_knm,
            m.shear_vy_kn,
            m.utilization,
            m.dcr_interaction,
            m.eigengate,
            m.svd_margin,
        );
    }
    csv
}

/// Exports live Member Design Summary rows to typed pretty-printed JSON.
pub fn export_member_design_json(members: &[StructuralMember]) -> Result<String, String> {
    serde_json::to_string_pretty(members).map_err(|e| format!("Member summary JSON export failed: {e}"))
}

/// Exports 3D BCF / Clash Issue Register pins to RFC-4180 CSV format.
pub fn export_bcf_issue_register_csv(pins: &[IfcxReviewPinBcf]) -> String {
    let mut csv = String::from(
        "PinID,Title,Severity,Status,Author,LinkedElement,East_m,North_m,Elev_m,Comment,TopicGUID,IfcxUUID,Discipline\r\n",
    );
    for p in pins {
        let _ = write!(
            csv,
            "{},{},{:?},{:?},{},{},{:.2},{:.2},{:.2},{},{},{},{}\r\n",
            p.id,
            csv_escape_field(&p.title),
            p.severity,
            p.status,
            csv_escape_field(&p.author),
            csv_escape_field(p.linked_element.as_deref().unwrap_or("")),
            p.pos_enu_m[0],
            p.pos_enu_m[1],
            p.pos_enu_m[2],
            csv_escape_field(&p.comment),
            csv_escape_field(&p.resolved_topic_guid()),
            csv_escape_field(p.ifcx_uuid.as_deref().unwrap_or("")),
            csv_escape_field(&p.discipline),
        );
    }
    csv
}

fn unescape_xml(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn extract_xml_attr(tag_head: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = tag_head.find(&needle)? + needle.len();
    let end = tag_head[start..].find('"')? + start;
    Some(unescape_xml(&tag_head[start..end]))
}

fn extract_xml_tag_text(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = block.find(&open)? + open.len();
    let e = block[s..].find(&close)? + s;
    Some(unescape_xml(block[s..e].trim()))
}

/// Exports 3D BCF 2.1 XML markup bound to canonical IFCX element UUIDs and 3D ENU camera viewpoints.
pub fn export_bcf_21_markup_xml(pins: &[IfcxReviewPinBcf], project_name: &str) -> String {
    use crate::core::ifcx::{deterministic_uuid_v5, IfcxReviewPinSeverity, IfcxReviewPinStatus};
    use crate::core::title_block::escape_xml;

    let mut xml = String::with_capacity(pins.len() * 640 + 256);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(
        xml,
        "<Bcf21Exchange version=\"2.1\" project=\"{}\" count=\"{}\">",
        escape_xml(project_name),
        pins.len()
    );
    for p in pins {
        let guid = p.resolved_topic_guid();
        let comment_guid = deterministic_uuid_v5(&format!("eigengraph:bcf:comment:{guid}:1"));
        let status_str = match p.status {
            IfcxReviewPinStatus::Open => "Open",
            IfcxReviewPinStatus::InReview => "InReview",
            IfcxReviewPinStatus::Resolved => "Resolved",
        };
        let priority = match p.severity {
            IfcxReviewPinSeverity::Info => "Low",
            IfcxReviewPinSeverity::Warning => "Normal",
            IfcxReviewPinSeverity::Critical => "High",
        };
        xml.push_str("  <Markup>\n");
        let _ = writeln!(
            xml,
            "    <Topic Guid=\"{}\" TopicType=\"{}\" TopicStatus=\"{status_str}\">",
            escape_xml(&guid),
            escape_xml(&p.discipline)
        );
        let _ = writeln!(xml, "      <Title>{}</Title>", escape_xml(&p.title));
        let _ = writeln!(xml, "      <Priority>{priority}</Priority>");
        let _ = writeln!(xml, "      <AssignedTo>{}</AssignedTo>", escape_xml(&p.author));
        let _ = writeln!(xml, "      <Description>{}</Description>", escape_xml(&p.comment));
        if let Some(ref uid) = p.ifcx_uuid {
            let _ = writeln!(xml, "      <ReferenceLink>{}</ReferenceLink>", escape_xml(uid));
        }
        if let Some(ref linked) = p.linked_element {
            let _ = writeln!(
                xml,
                "      <LinkedElement>{}</LinkedElement>",
                escape_xml(linked)
            );
        }
        xml.push_str("    </Topic>\n");
        let _ = writeln!(xml, "    <Comment Guid=\"{comment_guid}\">");
        let _ = writeln!(xml, "      <Author>{}</Author>", escape_xml(&p.author));
        let _ = writeln!(xml, "      <Comment>{}</Comment>", escape_xml(&p.comment));
        xml.push_str("    </Comment>\n");
        xml.push_str("    <VisualizationInfo>\n");
        if let Some(ref uid) = p.ifcx_uuid {
            xml.push_str("      <Components><Selection>");
            let _ = write!(
                xml,
                "<Component OriginatingSystem=\"EigenGraph-IFCX\" IfcGuid=\"{}\" />",
                escape_xml(uid)
            );
            xml.push_str("</Selection></Components>\n");
        }
        xml.push_str("      <PerspectiveCamera><CameraViewPoint>");
        let _ = write!(
            xml,
            "<X>{:.3}</X><Y>{:.3}</Y><Z>{:.3}</Z>",
            p.pos_enu_m[0], p.pos_enu_m[1], p.pos_enu_m[2]
        );
        xml.push_str("</CameraViewPoint></PerspectiveCamera>\n");
        xml.push_str("    </VisualizationInfo>\n");
        xml.push_str("  </Markup>\n");
    }
    xml.push_str("</Bcf21Exchange>\n");
    xml
}

/// Parses a pure-Rust BCF 2.1 XML markup exchange back into typed `IfcxReviewPinBcf` records.
pub fn parse_bcf_21_markup_xml(raw_xml: &str) -> Result<Vec<IfcxReviewPinBcf>, String> {
    use crate::core::ifcx::{IfcxReviewPinSeverity, IfcxReviewPinStatus};

    let mut blocks: Vec<&str> = Vec::new();
    let mut cursor = raw_xml;
    while let Some(s) = cursor.find("<Markup>") {
        let rest = &cursor[s + "<Markup>".len()..];
        let Some(e) = rest.find("</Markup>") else {
            break;
        };
        blocks.push(&rest[..e]);
        cursor = &rest[e + "</Markup>".len()..];
    }
    if blocks.is_empty() && raw_xml.contains("<Topic ") {
        blocks.push(raw_xml);
    }
    if blocks.is_empty() {
        return Err("No BCF 2.1 <Topic> entries found in XML payload.".to_string());
    }

    let mut out = Vec::with_capacity(blocks.len());
    for (idx, blk) in blocks.iter().enumerate() {
        let topic_start = blk
            .find("<Topic ")
            .ok_or_else(|| format!("Markup #{} is missing <Topic> element.", idx + 1))?;
        let topic_tail = &blk[topic_start..];
        let topic_end = topic_tail.find('>').unwrap_or(topic_tail.len());
        let topic_head = &topic_tail[..topic_end];

        let guid = extract_xml_attr(topic_head, "Guid").unwrap_or_default();
        let discipline = extract_xml_attr(topic_head, "TopicType")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Structural".to_string());
        let status = match extract_xml_attr(topic_head, "TopicStatus")
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "resolved" | "closed" => IfcxReviewPinStatus::Resolved,
            "inreview" | "in_review" | "inprogress" | "in_progress" | "active" => {
                IfcxReviewPinStatus::InReview
            }
            _ => IfcxReviewPinStatus::Open,
        };
        let severity = match extract_xml_tag_text(blk, "Priority")
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "low" | "info" => IfcxReviewPinSeverity::Info,
            "high" | "critical" | "blocker" => IfcxReviewPinSeverity::Critical,
            _ => IfcxReviewPinSeverity::Warning,
        };
        let title = extract_xml_tag_text(blk, "Title")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("BCF Issue #{}", idx + 1));
        let comment = extract_xml_tag_text(blk, "Comment")
            .or_else(|| extract_xml_tag_text(blk, "Description"))
            .unwrap_or_default();
        let author = extract_xml_tag_text(blk, "Author")
            .or_else(|| extract_xml_tag_text(blk, "AssignedTo"))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Peer Reviewer".to_string());
        let linked_element = extract_xml_tag_text(blk, "LinkedElement").filter(|s| !s.is_empty());
        let ifcx_uuid = extract_xml_attr(blk, "IfcGuid")
            .or_else(|| extract_xml_tag_text(blk, "ReferenceLink"))
            .filter(|s| !s.is_empty());

        let vp_block = blk
            .find("<CameraViewPoint>")
            .and_then(|s| {
                let r = &blk[s..];
                r.find("</CameraViewPoint>").map(|e| &r[..e])
            })
            .unwrap_or(blk);
        let px = extract_xml_tag_text(vp_block, "X")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);
        let py = extract_xml_tag_text(vp_block, "Y")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);
        let pz = extract_xml_tag_text(vp_block, "Z")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);

        out.push(IfcxReviewPinBcf {
            id: (idx as u64) + 1,
            title,
            comment,
            author,
            status,
            severity,
            pos_enu_m: [px, py, pz],
            linked_element,
            topic_guid: guid,
            ifcx_uuid,
            discipline,
        });
    }
    Ok(out)
}

/// Exports 3D BCF / Clash Issue Register pins to typed pretty-printed JSON.
pub fn export_bcf_issue_register_json(pins: &[IfcxReviewPinBcf]) -> Result<String, String> {
    serde_json::to_string_pretty(pins).map_err(|e| format!("BCF JSON export failed: {e}"))
}

/// Enhances the A3 landscape DED HTML5/SVG drawing set with a compact Print-to-PDF toolbar
/// (auto-hidden when printing via `@media print`) and exact A3 page sizing.
pub fn inject_print_toolbar_into_binder_html(raw_html: &str, project_name: &str) -> String {
    if raw_html.contains("eg-print-toolbar") {
        return raw_html.to_string();
    }
    let toolbar = format!(
        r##"<div id="eg-print-toolbar" style="position:sticky;top:0;z-index:50;display:flex;align-items:center;justify-content:space-between;padding:10px 18px;margin-bottom:12px;background:rgba(11,20,39,0.95);border-bottom:1px solid #334155;color:#e2e8f0;font-family:system-ui,-apple-system,sans-serif;font-size:13px;">
  <div><strong>{}</strong> — Pure-Vector A3 Landscape Construction Set (0% Raster)</div>
  <button type="button" onclick="window.print()" style="padding:7px 14px;border-radius:7px;border:1px solid #10b981;background:#059669;color:#fff;font-weight:700;cursor:pointer;">Print / Save A3 PDF</button>
</div>
<style>@media print {{ #eg-print-toolbar {{ display: none !important; }} }}</style>
"##,
        crate::core::title_block::escape_xml(project_name),
    );
    if let Some(pos) = raw_html.find("<body>") {
        let insert_at = pos + "<body>".len();
        let mut out = String::with_capacity(raw_html.len() + toolbar.len());
        out.push_str(&raw_html[..insert_at]);
        out.push('\n');
        out.push_str(&toolbar);
        out.push_str(&raw_html[insert_at..]);
        out
    } else {
        format!("{toolbar}{raw_html}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ifcx::{IfcxReviewPinSeverity, IfcxReviewPinStatus};
    use crate::core::starter_templates::{build_starter_template, StarterTemplateId};

    #[test]
    fn csv_escape_handles_rfc4180_and_formula_guard() {
        assert_eq!(csv_escape_field("Simple"), "Simple");
        assert_eq!(csv_escape_field("A, \"B\""), "\"A, \"\"B\"\"\"");
        assert_eq!(csv_escape_field("=SUM(A1:A2)"), "'=SUM(A1:A2)");
        assert_eq!(csv_escape_field("-12.5"), "-12.5");
    }

    #[test]
    fn boq_rab_member_and_bcf_exports_produce_valid_csv_and_json() {
        let proj = build_starter_template(StarterTemplateId::MidRiseOffice6Story);
        let boq = compute_boq_rab_report(&proj);
        assert!(boq.total_cost_idr > 0.0);
        assert!(boq.total_carbon_kgco2e > 0.0);
        let boq_csv = export_boq_rab_csv(&boq);
        assert!(boq_csv.starts_with("WBS,Discipline,"));
        assert!(boq_csv.contains("TOTAL,ALL,"));
        assert!(export_boq_rab_json(&boq).unwrap().contains("total_cost_idr"));

        let members = vec![StructuralMember {
            id: 1,
            name: "C1".to_string(),
            section: "K500x500".to_string(),
            utilization: 0.72,
            dcr_interaction: 0.68,
            eigengate: 0.89,
            ..StructuralMember::default()
        }];
        let m_csv = export_member_design_csv(&members);
        assert!(m_csv.contains("C1,K500x500"));
        assert!(m_csv.contains(",PASS\r\n"));
        assert!(export_member_design_json(&members).unwrap().contains("K500x500"));

        let pins = vec![IfcxReviewPinBcf {
            id: 7,
            title: "Check punching, Grid B2".to_string(),
            comment: "Verify =shear stirrups".to_string(),
            author: "Ir. Adi".to_string(),
            status: IfcxReviewPinStatus::Open,
            severity: IfcxReviewPinSeverity::Warning,
            pos_enu_m: [7.0, 14.0, 3.8],
            linked_element: Some("Slab:S2".to_string()),
            topic_guid: String::new(),
            ifcx_uuid: Some(IfcxReviewPinBcf::canonical_ifcx_uuid_for_element(
                crate::core::BimElementKind::Slab,
                2,
            )),
            discipline: "Structural".to_string(),
        }];
        let p_csv = export_bcf_issue_register_csv(&pins);
        assert!(p_csv.contains("\"Check punching, Grid B2\""));
        assert!(p_csv.contains("TopicGUID,IfcxUUID,Discipline"));
        assert!(export_bcf_issue_register_json(&pins).unwrap().contains("Slab:S2"));

        let html = inject_print_toolbar_into_binder_html("<html><body><section/></body></html>", "Office 6F");
        assert!(html.contains("eg-print-toolbar"));
        assert!(html.contains("window.print()"));
        assert!(html.contains("@media print"));
    }

    #[test]
    fn test_v107_u06_bcf_21_xml_roundtrip_with_ifcx_uuids() {
        let uid_col = IfcxReviewPinBcf::canonical_ifcx_uuid_for_element(
            crate::core::BimElementKind::Column,
            12,
        );
        let uid_wall = IfcxReviewPinBcf::canonical_ifcx_uuid_for_element(
            crate::core::BimElementKind::Wall,
            4,
        );
        let pins = vec![
            IfcxReviewPinBcf {
                id: 1,
                title: "Check C12 lap splice & <confinement>".to_string(),
                comment: "Increase hoop spacing at plastic hinge zone".to_string(),
                author: "Lead Structural".to_string(),
                status: IfcxReviewPinStatus::Open,
                severity: IfcxReviewPinSeverity::Critical,
                pos_enu_m: [6.0, 12.5, 3.5],
                linked_element: Some("Column #12".to_string()),
                topic_guid: String::new(),
                ifcx_uuid: Some(uid_col.clone()),
                discipline: "Structural".to_string(),
            },
            IfcxReviewPinBcf {
                id: 2,
                title: "Shear wall W4 coupling clearance".to_string(),
                comment: "Verified by peer team".to_string(),
                author: "Peer Reviewer".to_string(),
                status: IfcxReviewPinStatus::Resolved,
                severity: IfcxReviewPinSeverity::Warning,
                pos_enu_m: [-3.25, 4.0, 7.0],
                linked_element: Some("Wall #4".to_string()),
                topic_guid: String::new(),
                ifcx_uuid: Some(uid_wall.clone()),
                discipline: "PeerReview".to_string(),
            },
        ];

        let xml = export_bcf_21_markup_xml(&pins, "Tower Alpha");
        assert!(xml.contains("version=\"2.1\""));
        assert!(xml.contains("OriginatingSystem=\"EigenGraph-IFCX\""));
        assert!(xml.contains(&format!("IfcGuid=\"{uid_col}\"")));
        assert!(xml.contains("<CameraViewPoint>"));

        let parsed = parse_bcf_21_markup_xml(&xml).expect("parse BCF 2.1 XML");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].title, pins[0].title);
        assert_eq!(parsed[0].resolved_topic_guid(), pins[0].resolved_topic_guid());
        assert_eq!(parsed[0].ifcx_uuid.as_deref(), Some(uid_col.as_str()));
        assert_eq!(parsed[0].severity, IfcxReviewPinSeverity::Critical);
        assert_eq!(parsed[0].status, IfcxReviewPinStatus::Open);
        assert_eq!(parsed[0].discipline, "Structural");
        assert!((parsed[0].pos_enu_m[1] - 12.5).abs() < 1e-3);

        assert_eq!(parsed[1].status, IfcxReviewPinStatus::Resolved);
        assert_eq!(parsed[1].severity, IfcxReviewPinSeverity::Warning);
        assert_eq!(parsed[1].ifcx_uuid.as_deref(), Some(uid_wall.as_str()));
        assert_eq!(parsed[1].discipline, "PeerReview");
        assert!((parsed[1].pos_enu_m[0] + 3.25).abs() < 1e-3);
    }
}
