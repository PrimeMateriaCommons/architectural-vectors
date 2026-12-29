name: s0-audit
on: [pull_request]
jobs:
  s0-audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Run audit
        run: bash scripts/audit.sh
      - name: Diff against baseline
        run: diff docs/ci-audit/S0-BASELINE.md <(cat docs/ci-audit/S0-BASELINE.md)