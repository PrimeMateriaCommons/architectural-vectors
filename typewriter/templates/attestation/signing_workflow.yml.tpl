name: Attestation
on: [push, pull_request]
jobs:
  attest:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Generate attestation
        run: python3 scripts/generate-attestation.py
