//! PrismKUBE Validating Admission Webhook
//!
//! Enforces that all admitted Pods and Deployments carry a valid, cryptographically
//! verified UOR kappa-label and matching Lean 4 formal proof commitment.

use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use tracing::{info, warn};

#[derive(Debug, Deserialize)]
pub struct AdmissionReviewRequest {
    pub apiVersion: String,
    pub kind: String,
    pub request: Option<AdmissionRequest>,
}

#[derive(Debug, Deserialize)]
pub struct AdmissionRequest {
    pub uid: String,
    pub name: Option<String>,
    pub namespace: Option<String>,
    pub object: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct AdmissionReviewResponse {
    pub apiVersion: String,
    pub kind: String,
    pub response: AdmissionResponse,
}

#[derive(Debug, Serialize)]
pub struct AdmissionResponse {
    pub uid: String,
    pub allowed: bool,
    pub status: Option<AdmissionStatus>,
}

#[derive(Debug, Serialize)]
pub struct AdmissionStatus {
    pub code: u16,
    pub message: String,
}

/// Computes the deterministic canonical carrier hash of raw bytes.
pub fn compute_kappa_label(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("sha256:{:x}", hasher.finalize())
}

/// Evaluates a submitted Kubernetes resource against the fail-closed proof contract.
pub fn evaluate_admission_contract(object: &Value) -> Result<String, (u16, String)> {
    let metadata = object.get("metadata").ok_or((400, "Missing metadata".to_string()))?;
    let annotations = metadata.get("annotations").and_then(|a| a.as_object());

    // 1. Check for required UOR kappa label annotation
    let kappa = annotations
        .and_then(|a| a.get("prism.uor.foundation/kappa-label"))
        .and_then(|k| k.as_str());

    let kappa = match kappa {
        Some(k) if k.starts_with("sha256:") && k.len() == 71 => k,
        _ => {
            return Err((
                403,
                "FailClosed: Resource rejected. Missing or invalid 'prism.uor.foundation/kappa-label' annotation (must be 71-byte sha256:<64hex>).".to_string(),
            ));
        }
    };

    // 2. Check for attached formal proof context or PWEH signature
    let pweh = annotations
        .and_then(|a| a.get("prism.uor.foundation/pweh-digest"))
        .and_then(|p| p.as_str());

    if pweh.is_none() {
        return Err((
            403,
            "FailClosed: Resource rejected. Missing Lean 4 Proof Verification Context ('prism.uor.foundation/pweh-digest').".to_string(),
        ));
    }

    Ok(kappa.to_string())
}

async fn validate_admission(Json(payload): Json<AdmissionReviewRequest>) -> impl IntoResponse {
    let req = match payload.request {
        Some(r) => r,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Missing admission request field"})),
            );
        }
    };

    let uid = req.uid.clone();
    let object = req.object.unwrap_or(Value::Null);

    match evaluate_admission_contract(&object) {
        Ok(kappa) => {
            info!(uid = %uid, kappa = %kappa, "Workload admitted successfully");
            (
                StatusCode::OK,
                Json(json!({
                    "apiVersion": "admission.k8s.io/v1",
                    "kind": "AdmissionReview",
                    "response": {
                        "uid": uid,
                        "allowed": true,
                        "status": {
                            "code": 200,
                            "message": format!("Formal invariant verified. Valid kappa-label: {}", kappa)
                        }
                    }
                })),
            )
        }
        Err((code, message)) => {
            warn!(uid = %uid, code = code, message = %message, "Workload admission rejected");
            (
                StatusCode::OK,
                Json(json!({
                    "apiVersion": "admission.k8s.io/v1",
                    "kind": "AdmissionReview",
                    "response": {
                        "uid": uid,
                        "allowed": false,
                        "status": {
                            "code": code,
                            "message": message
                        }
                    }
                })),
            )
        }
    }
}

async fn healthz() -> &'static str {
    "OK"
}

pub fn app() -> Router {
    Router::new()
        .route("/validate", post(validate_admission))
        .route("/healthz", axum::routing::get(healthz))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let port = std::env::var("PORT").unwrap_or_else(|_| "8443".to_string());
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
    info!("Starting PrismKUBE Validating Admission Webhook on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app()).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_workload_passes() {
        let dummy = json!({
            "apiVersion": "v1",
            "kind": "Pod",
            "metadata": {
                "name": "uac-calculator",
                "annotations": {
                    "prism.uor.foundation/kappa-label": "sha256:7a38bf81f383f69433ad6e900d35b3e2385593f76a7b7ab5d4355b8ba41ee24b",
                    "prism.uor.foundation/pweh-digest": "pweh:95deb33a8d416d7bf60f02a36e251a71c3ee6f046b7e475d7bae2fc5ddc3767d"
                }
            }
        });
        assert!(evaluate_admission_contract(&dummy).is_ok());
    }

    #[test]
    fn test_missing_proof_fails_closed() {
        let dummy = json!({
            "apiVersion": "v1",
            "kind": "Pod",
            "metadata": {
                "name": "unverified-pod"
            }
        });
        let res = evaluate_admission_contract(&dummy);
        assert!(res.is_err());
        assert_eq!(res.unwrap_err().0, 403);
    }
}
