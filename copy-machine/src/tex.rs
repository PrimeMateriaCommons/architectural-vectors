//! Phase 0 `.tex` → `.av` parser for `#printaxiom` blocks.
//!
//! Grammar (fail-closed; PLAN_v1.0.1 §Phase 0):
//!
//!   #printaxiom <ident>
//!   statement: <text>
//!   axioms: <ident>[, <ident>]*        (optional; default: standard Lean axioms)
//!   targets: <lang>[, <lang>]*         (optional; default: rust, python, js)
//!
//! A block ends at the next `#printaxiom` or EOF. Lines beginning with `%` are
//! comments. Lines outside a block are ignored (regular LaTeX). Identifiers
//! match `[A-Za-z_][A-Za-z0-9_]*`, length ≤ 64.

use std::collections::BTreeSet;

pub const DEFAULT_AXIOMS: &[&str] = &["propext", "Quot.sound", "Classical.choice"];
pub const DEFAULT_TARGETS: &[&str] = &["rust", "python", "js"];
pub const ALLOWED_TARGETS: &[&str] = &["rust", "python", "js", "c", "wasm", "go", "ts", "json", "tex"];
pub const SCHEMA_ID: &str = "archi-vectors/tex-printaxiom/1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TexAxiom {
    pub id: String,
    pub statement: String,
    pub axioms: Vec<String>,   // sorted, deduped
    pub targets: Vec<String>,  // sorted, deduped
}

#[derive(Debug)]
pub struct ParseError { pub line: usize, pub message: String }
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}
impl std::error::Error for ParseError {}

fn err(line: usize, msg: impl Into<String>) -> ParseError { ParseError { line, message: msg.into() } }

fn valid_ident(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 { return false; }
    let mut c = s.chars();
    match c.next() {
        Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {}
        _ => return false,
    }
    c.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn valid_axiom_ident(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 { return false; }
    let mut c = s.chars();
    match c.next() {
        Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {}
        _ => return false,
    }
    c.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.')
}

fn parse_list(value: &str, line: usize, field: &str) -> Result<Vec<String>, ParseError> {
    let mut out = Vec::new();
    for item in value.split(',') {
        let t = item.trim();
        if t.is_empty() { return Err(err(line, format!("empty {field} entry"))); }
        if field == "axioms" {
            if !valid_axiom_ident(t) { return Err(err(line, format!("invalid {field} entry {t:?}"))); }
        } else if !valid_ident(t) {
            return Err(err(line, format!("invalid {field} entry {t:?}")));
        }
        out.push(t.to_string());
    }
    if out.is_empty() { return Err(err(line, format!("empty {field} list"))); }
    let mut seen = BTreeSet::new();
    for t in &out {
        if !seen.insert(t.clone()) { return Err(err(line, format!("duplicate {field} entry {t:?}"))); }
    }
    Ok(out)
}

#[derive(Default)]
struct Partial {
    id: String,
    statement: Option<String>,
    axioms: Option<Vec<String>>,
    targets: Option<Vec<String>>,
}

fn finalize(p: Partial, line: usize) -> Result<TexAxiom, ParseError> {
    let statement = p.statement.ok_or_else(|| err(line, format!("missing `statement:` for {:?}", p.id)))?;
    let mut axioms = p.axioms.unwrap_or_else(|| DEFAULT_AXIOMS.iter().map(|s| s.to_string()).collect());
    axioms.sort();
    let mut targets = p.targets.unwrap_or_else(|| DEFAULT_TARGETS.iter().map(|s| s.to_string()).collect());
    targets.sort();
    Ok(TexAxiom { id: p.id, statement, axioms, targets })
}

pub fn parse_tex(source: &str) -> Result<Vec<TexAxiom>, ParseError> {
    let mut out: Vec<TexAxiom> = Vec::new();
    let mut seen_ids: BTreeSet<String> = BTreeSet::new();
    let mut cur: Option<Partial> = None;

    for (i, raw) in source.lines().enumerate() {
        let line = i + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('%') { continue; }

        if let Some(rest) = trimmed.strip_prefix("#printaxiom") {
            if let Some(p) = cur.take() {
                let ax = finalize(p, line)?;
                if !seen_ids.insert(ax.id.clone()) {
                    return Err(err(line, format!("duplicate axiom id {:?}", ax.id)));
                }
                out.push(ax);
            }
            let id = rest.trim();
            if id.is_empty() { return Err(err(line, "empty axiom id")); }
            if !valid_ident(id) { return Err(err(line, format!("invalid axiom id {id:?}"))); }
            cur = Some(Partial { id: id.to_string(), ..Default::default() });
            continue;
        }

        let Some(p) = cur.as_mut() else { continue; };  // outside a block: ignore

        let Some((key, value)) = trimmed.split_once(':') else {
            return Err(err(line, format!("expected `key: value`, got {trimmed:?}")));
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "statement" => {
                if p.statement.is_some() { return Err(err(line, "duplicate `statement:`")); }
                if value.is_empty() { return Err(err(line, "empty `statement:`")); }
                p.statement = Some(value.to_string());
            }
            "axioms" => {
                if p.axioms.is_some() { return Err(err(line, "duplicate `axioms:`")); }
                p.axioms = Some(parse_list(value, line, "axioms")?);
            }
            "targets" => {
                if p.targets.is_some() { return Err(err(line, "duplicate `targets:`")); }
                let items = parse_list(value, line, "targets")?;
                for t in &items {
                    if !ALLOWED_TARGETS.contains(&t.as_str()) {
                        return Err(err(line, format!("unknown target {t:?}")));
                    }
                }
                p.targets = Some(items);
            }
            other => return Err(err(line, format!("unknown field {other:?}"))),
        }
    }

    if let Some(p) = cur.take() {
        let last = source.lines().count();
        let ax = finalize(p, last)?;
        if !seen_ids.insert(ax.id.clone()) {
            return Err(err(last, format!("duplicate axiom id {:?}", ax.id)));
        }
        out.push(ax);
    }

    if out.is_empty() { return Err(err(0, "no `#printaxiom` blocks in input")); }
    Ok(out)
}

/// Canonical `.av` envelope for a `TexAxiom`. Keys sorted by `serde_json`'s
/// default `BTreeMap`; arrays sorted; single trailing newline.
pub fn envelope_value(ax: &TexAxiom) -> serde_json::Value {
    serde_json::json!({
        "schema":    SCHEMA_ID,
        "axiom_id":  ax.id,
        "statement": ax.statement,
        "axioms":    ax.axioms,
        "targets":   ax.targets,
    })
}

pub fn envelope_bytes(ax: &TexAxiom) -> Vec<u8> {
    let v = envelope_value(ax);
    let mut s = serde_json::to_string(&v).expect("serialize envelope");
    s.push('\n');
    s.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_one_block() {
        let src = "#printaxiom axiom_assoc\nstatement: (a * b) * c = a * (b * c)\naxioms: propext, Quot.sound, Classical.choice\ntargets: rust, python, js\n";
        let axs = parse_tex(src).unwrap();
        assert_eq!(axs.len(), 1);
        let a = &axs[0];
        assert_eq!(a.id, "axiom_assoc");
        assert_eq!(a.axioms, vec!["Classical.choice", "Quot.sound", "propext"]);
        assert_eq!(a.targets, vec!["js", "python", "rust"]);
    }

    #[test]
    fn rejects_malformed() {
        for bad in [
            "#printaxiom\nstatement: x\n",                  // empty id
            "#printaxiom axiom_x\naxioms: propext\n",       // missing statement
            "#printaxiom a\nstatement: x\n#printaxiom a\nstatement: y\n", // dup id
            "#printaxiom a\nstatement: x\ntargets: cobol\n",// unknown target
            "#printaxiom a\nstatement: x\naxioms: propext, propext\n",    // dup axiom
            "#printaxiom a\nstatement: x\nbogus: y\n",      // unknown field
            "% nothing\n",                                   // no blocks
        ] {
            assert!(parse_tex(bad).is_err(), "expected HALT on: {bad:?}");
        }
    }

    #[test]
    fn defaults_apply() {
        let ax = &parse_tex("#printaxiom a\nstatement: x\n").unwrap()[0];
        assert_eq!(ax.axioms, vec!["Classical.choice", "Quot.sound", "propext"]);
        assert_eq!(ax.targets, vec!["js", "python", "rust"]);
    }
}
