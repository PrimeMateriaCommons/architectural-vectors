# S0 Baseline Pipeline Audit

Generated from contract: {{contract_id}}
Contract hash: {{contract_hash}}

## Schema (fields: {{field_names}})

| job | path_read | assertion | instance | name_matches_assertion | status | blocker | skip_reason | fixable | overclaim_note | path_class |
|---|---|---|---|---|---|---|---|---|---|---|

## Acceptance criteria

- S0.1: Every job enumerated with all six fields: {{job}}, {{path_read}}, {{assertion}}, {{instance}}, {{name_matches_assertion}}, {{status}}
- S0.2: status is one of green/red/declared-skip/blocked/undefined; {{blocker}}, {{skip_reason}}, {{fixable}} required as specified
- S0.3: {{name_matches_assertion}} false appears in overclaim catalog with {{overclaim_note}}
- S0.4: {{path_class}} classifies every row
- S0.5: Typewriter audit is a real sub-table
- S0.6: Audit script checked in, versioned, tested
- S0.7: Content-addressed sha256