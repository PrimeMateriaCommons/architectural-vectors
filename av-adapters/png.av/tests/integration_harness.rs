use png_av::{
    emit_anchor, run_audit_gate, sign_bundle, validate_png_magic, verify_before_compile, PngAvError,
    PngChunk, PNG_MAGIC,
};

#[test]
fn full_png_av_pipeline_harness() {
    // Build a minimal valid PNG with an avEC private ancillary chunk.
    let mut png = Vec::from(PNG_MAGIC);
    let ihdr = PngChunk { kind: *b"IHDR", data: vec![0; 13] };
    let avec = PngChunk { kind: *b"avEC", data: b"wasm-payload".to_vec() };
    let iend = PngChunk { kind: *b"IEND", data: vec![] };
    png.extend_from_slice(&ihdr.encode());
    png.extend_from_slice(&avec.encode());
    png.extend_from_slice(&iend.encode());

    // ADR-001 & ADR-002
    assert_eq!(validate_png_magic(&png), Ok(()));
    let chunks = PngChunk::decode_all(&png).expect("decode chunks");
    assert_eq!(chunks.len(), 3);
    assert_eq!(&chunks[1].kind, b"avEC");

    // ADR-003
    let anchor = emit_anchor(&png, "sha256:kappa-0").expect("emit anchor");
    assert_eq!(anchor.chain_verdict, "NOT_EVALUATED");

    // ADR-004
    assert!(verify_before_compile(&png, &anchor.container_hash, "sha256:kappa-0").is_ok());
    assert_eq!(
        verify_before_compile(&png, "sha256:wrong", "sha256:kappa-0"),
        Err(PngAvError::VerifyBeforeCompileFailed)
    );

    // ADR-005 & ADR-006
    let signed = sign_bundle("{\"anchor\":\"ok\"}", "sig-ed25519-ok").expect("sign");
    assert_eq!(
        run_audit_gate(&png, &anchor.container_hash, "sha256:kappa-0", &signed),
        Ok(())
    );
}

#[test]
fn moved_fixtures_are_wired_and_valid() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let ref_png = std::fs::read(format!("{manifest_dir}/container/ref-png.png"))
        .expect("container/ref-png.png should exist");
    assert_eq!(validate_png_magic(&ref_png), Ok(()));
    let chunks = PngChunk::decode_all(&ref_png).expect("decode ref-png.png chunks");
    assert!(!chunks.is_empty());

    for rel in [
        "container/ref-png.av",
        "bytecode/ref-png.av",
        "bytecode/core-wasm-declared.av",
    ] {
        let path = format!("{manifest_dir}/{rel}");
        let content = std::fs::read_to_string(&path).expect("fixture should be readable");
        assert!(!content.trim().is_empty(), "{rel} should not be empty");
    }
}
