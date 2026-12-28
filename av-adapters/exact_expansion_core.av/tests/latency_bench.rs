use std::time::Instant;
use prismex_core::{
    ExecutionGate, GateVerdict, PetcState, ProposalContext, ProposalPayload, StabilityWitness,
    StateTransition,
};

#[test]
fn benchmark_tier_l0_gate_latency() {
    let mut gate = ExecutionGate::new(1.0);
    let proposal = ProposalPayload {
        proposal_id: "prop_bench".to_string(),
        state_transition: StateTransition {
            operator: "Xi_bench".to_string(),
            target_component: "bench_target".to_string(),
            action_vector: vec![2, 3, 5],
        },
        context: ProposalContext {
            user_id: "usr_bench".to_string(),
            timestamp: "2026-10-21T16:00:00Z".to_string(),
        },
    };

    let state = PetcState::new(vec![2, 3, 5], vec![1, 1, 1]).unwrap();
    let stability = StabilityWitness::evaluate(400_000, 200_000, 300_000, 50_000).unwrap();

    // 1. Benchmark Tier L0 Fast-Path Interlock (Requirement: <= 100 ns)
    let iterations_l0 = 1_000_000;
    // Warm-up
    for _ in 0..10_000 {
        let _ = gate.fast_path_check(&state, &stability, true, 0.0);
    }
    let start_l0 = Instant::now();
    for _ in 0..iterations_l0 {
        let verdict = gate.fast_path_check(&state, &stability, true, 0.0);
        assert_eq!(verdict, GateVerdict::Permit);
    }
    let elapsed_l0 = start_l0.elapsed();
    let avg_l0_ns = elapsed_l0.as_nanos() as f64 / iterations_l0 as f64;

    // 2. Benchmark Full Actuation with Trace Atom Generation (Requirement: <= 1 ms)
    let iterations_l1 = 50_000;
    let start_l1 = Instant::now();
    for _ in 0..iterations_l1 {
        let resp = gate.actuate(&proposal, &state, &stability, true, 0.0);
        assert_eq!(resp.status_code, 200);
    }
    let elapsed_l1 = start_l1.elapsed();
    let avg_l1_us = elapsed_l1.as_micros() as f64 / iterations_l1 as f64;

    println!("\n=== PrismEX Latency Verification (ADR-0176 PX5) ===");
    println!("Tier L0 Fast-Path (1M iters): total {elapsed_l0:?}, avg {avg_l0_ns:.2} ns (Spec: <= 100 ns)");
    println!("Tier L1 Full Actuation (50k iters): total {elapsed_l1:?}, avg {avg_l1_us:.2} µs (Spec: <= 1 ms)");
    println!("===================================================\n");

    assert!(avg_l0_ns <= 100.0, "Tier L0 fast path exceeded 100 ns budget");
    assert!(avg_l1_us <= 1000.0, "Tier L1 full actuation exceeded 1 ms budget");
}
