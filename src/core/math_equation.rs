//! math_equation.rs — Pure-Rust Engineering Mathematical Equation Formatter (`wasm32`-safe).
//!
//! Converts ASCII/shorthand structural engineering formulas (e.g., `S_DS = (2/3)*F_a*S_s`,
//! `E_c = 4700*sqrt(f'_c) MPa`, `T_a = C_t*h_n^x ; T_1 <= C_u*T_a`) into structured typed runs
//! for crisp `egui::text::LayoutJob` rendering (true subscripts, superscripts, and color-coded
//! operators/symbols), readable Unicode plain text, and 0%-raster pure-vector SVG `<tspan>` output.

/// Semantic classification of a formatted mathematical equation token run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EquationRunKind {
    Normal,
    Subscript,
    Superscript,
    Operator,
    Symbol,
}

/// Single contiguous run produced by [`parse_equation_runs`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquationRun {
    pub text: String,
    pub kind: EquationRunKind,
}

/// Normalizes ASCII engineering shorthand into clean Unicode mathematical notation while preserving
/// `_` and `^` structural markers for downstream subscript/superscript parsing.
pub fn normalize_equation_symbols(raw: &str) -> String {
    let mut s = raw
        .replace("f'_c", "f′_c")
        .replace("f'c", "f′_c")
        .replace("fc'", "f′_c")
        .replace("sqrt(", "√(")
        .replace("<=", "≤")
        .replace(">=", "≥")
        .replace("!=", "≠")
        .replace("~=", "≈")
        .replace("+-", "±")
        .replace("->", "→");

    // Replace word-bounded Greek names cleanly without corrupting identifiers such as "section".
    for (ascii, uni) in [
        ("Delta", "Δ"),
        ("delta", "δ"),
        ("theta", "θ"),
        ("lambda", "λ"),
        ("sigma", "σ"),
        ("phi", "φ"),
        ("eta", "η"),
    ] {
        s = replace_word_token(&s, ascii, uni);
    }

    s.replace('*', "·")
}

fn replace_word_token(input: &str, target: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(idx) = rest.find(target) {
        let before_ok = rest[..idx]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphabetic());
        let after_idx = idx + target.len();
        let after_ok = rest[after_idx..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphabetic());
        if before_ok && after_ok {
            out.push_str(&rest[..idx]);
            out.push_str(replacement);
            rest = &rest[after_idx..];
        } else {
            out.push_str(&rest[..after_idx]);
            rest = &rest[after_idx..];
        }
    }
    out.push_str(rest);
    out
}

fn is_math_operator(ch: char) -> bool {
    matches!(
        ch,
        '=' | '≤' | '≥' | '≠' | '≈' | '±' | '→' | '·' | '×' | '÷' | '+' | ';'
    )
}

fn is_math_symbol(ch: char) -> bool {
    matches!(
        ch,
        'φ' | 'Δ' | 'δ' | 'η' | 'θ' | 'λ' | 'σ' | '√' | 'π' | 'Σ' | '′'
    )
}

fn push_run(out: &mut Vec<EquationRun>, text: String, kind: EquationRunKind) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = out.last_mut() {
        if last.kind == kind && matches!(kind, EquationRunKind::Normal | EquationRunKind::Operator | EquationRunKind::Symbol) {
            last.text.push_str(&text);
            return;
        }
    }
    out.push(EquationRun { text, kind });
}

/// Parses an engineering formula into typed runs (`Normal`, `Subscript`, `Superscript`, `Operator`, `Symbol`).
pub fn parse_equation_runs(raw: &str) -> Vec<EquationRun> {
    let norm = normalize_equation_symbols(raw);
    let chars: Vec<char> = norm.chars().collect();
    let mut out: Vec<EquationRun> = Vec::new();
    let mut i = 0usize;

    while i < chars.len() {
        let ch = chars[i];
        if (ch == '_' || ch == '^') && i + 1 < chars.len() {
            let kind = if ch == '_' {
                EquationRunKind::Subscript
            } else {
                EquationRunKind::Superscript
            };
            i += 1;
            let mut token = String::new();
            if chars[i] == '{' {
                i += 1;
                while i < chars.len() && chars[i] != '}' {
                    token.push(chars[i]);
                    i += 1;
                }
                if i < chars.len() && chars[i] == '}' {
                    i += 1;
                }
            } else {
                while i < chars.len()
                    && (chars[i].is_alphanumeric() || matches!(chars[i], '\'' | '′' | '-'))
                {
                    token.push(chars[i]);
                    i += 1;
                }
            }
            if !token.is_empty() {
                push_run(&mut out, token, kind);
            } else {
                push_run(&mut out, ch.to_string(), EquationRunKind::Normal);
            }
            continue;
        }

        if is_math_operator(ch) || ch == '/' {
            push_run(&mut out, ch.to_string(), EquationRunKind::Operator);
        } else if is_math_symbol(ch) {
            push_run(&mut out, ch.to_string(), EquationRunKind::Symbol);
        } else {
            push_run(&mut out, ch.to_string(), EquationRunKind::Normal);
        }
        i += 1;
    }

    out
}

/// Formats an engineering formula into clean readable plain Unicode (for logs, CSV, and tooltips).
pub fn format_equation_unicode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for run in parse_equation_runs(raw) {
        out.push_str(&run.text);
    }
    out
}

fn escape_xml_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Emits XML-safe pure-vector SVG `<tspan>` fragments with true `sub`/`super` baseline shifts (`0%` raster).
pub fn format_equation_svg_tspans(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 2 + 16);
    for run in parse_equation_runs(raw) {
        let esc = escape_xml_text(&run.text);
        match run.kind {
            EquationRunKind::Subscript => {
                out.push_str(&format!(
                    r#"<tspan baseline-shift="sub" font-size="72%">{esc}</tspan>"#
                ));
            }
            EquationRunKind::Superscript => {
                out.push_str(&format!(
                    r#"<tspan baseline-shift="super" font-size="72%">{esc}</tspan>"#
                ));
            }
            _ => out.push_str(&esc),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_equation_parser_subscripts_superscripts_and_svg() {
        let runs = parse_equation_runs("T_a = C_t * h_n^x ; T_1 <= C_u * T_a");
        assert!(runs.iter().any(|r| r.kind == EquationRunKind::Subscript && r.text == "a"));
        assert!(runs.iter().any(|r| r.kind == EquationRunKind::Subscript && r.text == "n"));
        assert!(runs.iter().any(|r| r.kind == EquationRunKind::Superscript && r.text == "x"));
        assert!(runs.iter().any(|r| r.kind == EquationRunKind::Operator && r.text.contains('≤')));

        let uni = format_equation_unicode("E_c = 4700 * sqrt(f'_c) MPa");
        assert!(uni.contains("√(f′c)"));
        assert!(uni.contains("·"));

        let svg = format_equation_svg_tspans("S_DS <= 0.85 ; h_n^{0.75}");
        assert!(svg.contains(r#"baseline-shift="sub""#));
        assert!(svg.contains(r#"baseline-shift="super""#));
        assert!(svg.contains("&lt;") || svg.contains('≤'));
        assert!(!svg.contains("<image"));
    }
}
