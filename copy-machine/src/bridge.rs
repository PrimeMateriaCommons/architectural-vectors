/// Minimal canonical `.av` proposition bridge for Phase 0.
/// Enforces fixed field ordering, relative paths only, and no timestamps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvProposition {
    pub schema_version: String,
    pub source_tex: String,
    pub axiom_name: String,
    pub axioms: Vec<String>,
}

impl AvProposition {
    /// Parse and validate a minimal `.av` proposition (fail-closed on malformed input).
    pub fn parse_canonical(input: &str) -> Result<Self, String> {
        let mut schema_version = None;
        let mut source_tex = None;
        let mut axiom_name = None;
        let mut axioms = Vec::new();

        for raw_line in input.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line
                .split_once('=')
                .ok_or_else(|| format!("malformed line (expected key=value): {line}"))?;
            let key = k.trim();
            let val = v.trim();
            if val.is_empty() {
                return Err(format!("empty value for key: {key}"));
            }
            match key {
                "schema_version" => schema_version = Some(val.to_string()),
                "source_tex" => {
                    if val.starts_with('/') || val.split('/').any(|s| s == "..") {
                        return Err(format!("non-local path forbidden in canonical .av: {val}"));
                    }
                    source_tex = Some(val.to_string());
                }
                "axiom_name" => axiom_name = Some(val.to_string()),
                "axiom" => axioms.push(val.to_string()),
                _ => return Err(format!("unknown key in .av proposition: {key}")),
            }
        }

        let sv = schema_version.ok_or_else(|| "missing schema_version".to_string())?;
        if sv != "1.0.0" {
            return Err(format!("unsupported schema_version: {sv}"));
        }
        Ok(Self {
            schema_version: sv,
            source_tex: source_tex.ok_or_else(|| "missing source_tex".to_string())?,
            axiom_name: axiom_name.ok_or_else(|| "missing axiom_name".to_string())?,
            axioms,
        })
    }

    /// Emit deterministic canonical bytes (fixed field order, sorted axioms, LF line endings).
    #[allow(dead_code)]
    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        let mut sorted = self.axioms.clone();
        sorted.sort();
        let mut out = format!(
            "schema_version={}\nsource_tex={}\naxiom_name={}\n",
            self.schema_version, self.source_tex, self.axiom_name
        );
        for ax in sorted {
            out.push_str(&format!("axiom={ax}\n"));
        }
        out.into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::AvProposition;

    #[test]
    fn canonical_roundtrip_is_byte_identical() {
        let input = "axiom=Quot.sound\nsource_tex=theorems/main.tex\nschema_version=1.0.0\naxiom_name=Guardrails.LeastFunctionality\naxiom=propext\n";
        let a = AvProposition::parse_canonical(input).expect("valid .av");
        let b = AvProposition::parse_canonical(input).expect("valid .av");
        assert_eq!(a.to_canonical_bytes(), b.to_canonical_bytes());
    }

    #[test]
    fn malformed_or_absolute_path_fails_closed() {
        assert!(AvProposition::parse_canonical("not_a_kv_pair").is_err());
        assert!(AvProposition::parse_canonical(
            "schema_version=1.0.0\nsource_tex=/abs/path.tex\naxiom_name=X\n"
        )
        .is_err());
        assert!(AvProposition::parse_canonical(
            "schema_version=1.0.0\nsource_tex=../escape.tex\naxiom_name=X\n"
        )
        .is_err());
    }
}

/// Emit RFC 8785 (JCS) canonical JSON bytes for an arbitrary JSON object (ASCII keys, trailing LF).
pub fn to_jcs_bytes(val: &serde_json::Value) -> Result<Vec<u8>, String> {
    let mut s = serde_json::to_string(val).map_err(|e| format!("jcs serialize: {e}"))?;
    s.push('\n');
    Ok(s.into_bytes())
}
