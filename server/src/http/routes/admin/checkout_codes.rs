use axum::{
    debug_handler,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
};
use engine_core::error::EngineError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thirdweb_core::auth::ThirdwebAuth;
use utoipa::ToSchema;

use crate::http::{
    error::ApiEngineError,
    extractors::{EngineJson, SuperAdminAuthExtractor},
    server::EngineServerState,
    types::SuccessResponse,
};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckoutProject {
    Gohay,
    Aicotoken,
    AiAdvisor,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceAccessibilityMetadata {
    pub invoice_reference: String,
    pub invoice_total_minor: u64,
    pub currency: String,
    pub locale: String,
    pub accessibility_label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen_reader_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android_content_description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CheckoutCodeValidationRequest {
    pub checkout_code: String,
    pub project: CheckoutProject,
    pub invoice: InvoiceAccessibilityMetadata,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub metadata_tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CheckoutGovernanceSnapshot {
    pub requires_super_admin: bool,
    pub required_header: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ThirdwebIntegrationContext {
    pub rpc_base_url: String,
    pub bundler_base_url: String,
    pub paymaster_base_url: String,
    pub auth_headers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CheckoutCodeValidationResponse {
    pub project: CheckoutProject,
    pub normalized_checkout_code: String,
    /// Syntax check only; does not mean the code was issued or applies to the project.
    pub format_valid: bool,
    pub governance: CheckoutGovernanceSnapshot,
    pub thirdweb_context: ThirdwebIntegrationContext,
    pub invoice: InvoiceAccessibilityMetadata,
    pub metadata_tags: Vec<String>,
}

#[utoipa::path(
    post,
    operation_id = "validateCheckoutCode",
    path = "/admin/checkout-codes/validate",
    tag = "Admin",
    request_body = CheckoutCodeValidationRequest,
    responses(
        (status = 200, description = "Checkout code format checked (issuance is not verified), with project metadata and governance context", body = SuccessResponse<CheckoutCodeValidationResponse>, content_type = "application/json"),
    ),
    params(
        ("x-super-admin-token" = String, Header, description = "Super-admin access token"),
    )
)]
#[debug_handler]
pub async fn validate_checkout_code(
    _auth: SuperAdminAuthExtractor,
    State(state): State<EngineServerState>,
    EngineJson(payload): EngineJson<CheckoutCodeValidationRequest>,
) -> Result<impl IntoResponse, ApiEngineError> {
    validate_checkout_code_request(&payload)?;

    let normalized_checkout_code = normalize_checkout_code(&payload.checkout_code);
    let format_valid = is_valid_checkout_code_format(&normalized_checkout_code);
    let thirdweb_context = build_thirdweb_context(&state)?;

    let response = CheckoutCodeValidationResponse {
        project: payload.project,
        normalized_checkout_code,
        format_valid,
        governance: CheckoutGovernanceSnapshot {
            requires_super_admin: true,
            required_header: "x-super-admin-token".to_string(),
        },
        thirdweb_context,
        invoice: payload.invoice,
        metadata_tags: normalize_metadata_tags(payload.metadata_tags),
    };

    Ok((StatusCode::OK, Json(SuccessResponse::new(response))))
}

fn validate_checkout_code_request(
    payload: &CheckoutCodeValidationRequest,
) -> Result<(), ApiEngineError> {
    if normalize_checkout_code(&payload.checkout_code).is_empty() {
        return Err(validation_error("checkoutCode must be non-empty"));
    }

    if payload.invoice.invoice_reference.trim().is_empty() {
        return Err(validation_error(
            "invoice.invoiceReference must be non-empty",
        ));
    }

    let currency = payload.invoice.currency.trim();
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return Err(validation_error(
            "invoice.currency must be a 3-letter currency code",
        ));
    }

    if payload.invoice.locale.trim().is_empty() {
        return Err(validation_error("invoice.locale must be non-empty"));
    }

    if payload.invoice.accessibility_label.trim().is_empty() {
        return Err(validation_error(
            "invoice.accessibilityLabel must be non-empty",
        ));
    }

    if payload.metadata_tags.len() > 32 {
        return Err(validation_error("metadataTags cannot exceed 32 items"));
    }

    Ok(())
}

fn validation_error(message: &str) -> ApiEngineError {
    ApiEngineError(EngineError::ValidationError {
        message: message.to_string(),
    })
}

fn normalize_checkout_code(raw_code: &str) -> String {
    raw_code.trim().to_ascii_uppercase()
}

fn is_valid_checkout_code_format(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 64
        && code
            .chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '-' || ch == '_')
}

fn normalize_metadata_tags(tags: Vec<String>) -> Vec<String> {
    tags.into_iter()
        .map(|tag| tag.trim().to_ascii_lowercase())
        .filter(|tag| !tag.is_empty())
        .collect()
}

fn build_thirdweb_context(
    state: &EngineServerState,
) -> Result<ThirdwebIntegrationContext, ApiEngineError> {
    let mut auth_headers = ThirdwebAuth::SecretKey(state.chains.secret_key.clone())
        .to_header_map()
        .map_err(EngineError::from)?
        .keys()
        .map(|name| name.as_str().to_string())
        .collect::<Vec<_>>();
    auth_headers.sort();

    Ok(ThirdwebIntegrationContext {
        rpc_base_url: state.chains.rpc_base_url.clone(),
        bundler_base_url: state.chains.bundler_base_url.clone(),
        paymaster_base_url: state.chains.paymaster_base_url.clone(),
        auth_headers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_request() -> CheckoutCodeValidationRequest {
        CheckoutCodeValidationRequest {
            checkout_code: " demo-42 ".to_string(),
            project: CheckoutProject::Gohay,
            invoice: InvoiceAccessibilityMetadata {
                invoice_reference: "INV-001".to_string(),
                invoice_total_minor: 1500,
                currency: "USD".to_string(),
                locale: "en-US".to_string(),
                accessibility_label: "Invoice amount and code summary".to_string(),
                screen_reader_hint: Some("Double tap to open invoice breakdown".to_string()),
                android_content_description: Some("Invoice summary card".to_string()),
            },
            metadata_tags: vec![" Beta ".to_string(), String::new(), "android".to_string()],
        }
    }

    #[test]
    fn checkout_code_normalization_uppercases_and_trims() {
        assert_eq!(normalize_checkout_code("  gohay-12  "), "GOHAY-12");
    }

    #[test]
    fn checkout_code_validation_rejects_empty_accessibility_label() {
        let mut payload = sample_request();
        payload.invoice.accessibility_label = "   ".to_string();

        assert!(validate_checkout_code_request(&payload).is_err());
    }

    #[test]
    fn checkout_code_policy_rejects_invalid_characters() {
        assert!(!is_valid_checkout_code_format("INVALID CODE!"));
        assert!(is_valid_checkout_code_format("VALID_CODE-01"));
    }

    #[test]
    fn checkout_code_validation_requires_alphabetic_currency() {
        for currency in ["123", "U$D", "€"] {
            let mut payload = sample_request();
            payload.invoice.currency = currency.to_string();

            assert!(validate_checkout_code_request(&payload).is_err());
        }
    }

    #[test]
    fn metadata_tags_are_normalized() {
        assert_eq!(
            normalize_metadata_tags(vec![
                " Beta ".to_string(),
                "ANDROID".to_string(),
                String::new(),
            ]),
            vec!["beta".to_string(), "android".to_string()]
        );
    }
}
