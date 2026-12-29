{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [{"name": "{{subject_name}}", "digest": {"sha256": "{{subject_digest}}"}],
  "predicateType": "https://av/typewriter-render/v1",
  "predicate": {
    "contract": "{{contract_hash}}",
    "template": "{{template_hash}}",
    "typewriter_version": "{{typewriter_version}}",
    "rendered_at": "2026-12-12T00:00:00Z"
  }
}
