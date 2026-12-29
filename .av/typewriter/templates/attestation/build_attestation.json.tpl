{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [{"name": "{{subject_name}}", "digest": {"sha256": "{{subject_digest}}"}],
  "predicateType": "https://slsa.dev/provenance/v1",
  "predicate": {
    "buildDefinition": {
      "buildType": "https://av/build/v1",
      "externalParameters": {"source": "commit-sha", "lockfile": "lock-hash"},
      "internalParameters": {"toolchain_pins": {}},
      "resolvedDependencies": []
    },
    "runDetails": {
      "builder": {"id": "github-actions"},
      "metadata": {"invocationId": "run-1", "startedOn": "2026-12-12T00:00:00Z", "finishedOn": "2026-12-12T00:00:00Z"},
      "verification_instances": {{verification_instances}}
    }
  }
}
