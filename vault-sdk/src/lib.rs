use alloy::{
    consensus::TypedTransaction,
    dyn_abi::TypedData,
    eips::eip7702::SignedAuthorization,
    primitives::{Address, ChainId, U256},
    rpc::types::Authorization,
};
use solana_sdk::{pubkey::Pubkey, signature::Signature, transaction::VersionedTransaction};
use vault_types::{
    Policy,
    enclave::{auth::Auth, encrypted::eoa::MessageFormat},
    userop::{UserOperationV06Rules, UserOperationV07Rules},
};

pub mod error {
    use thiserror::Error;

    #[derive(Debug, Clone, Error)]
    pub enum VaultError {
        #[error("enclave error {code}: {message}")]
        EnclaveError {
            code: i32,
            message: String,
            details: Option<String>,
        },
        #[error("vault error: {message}")]
        Other { message: String },
    }
}

#[derive(Debug, Clone)]
pub struct VaultClient {
    pub base_url: String,
}

#[derive(Debug, Clone)]
pub struct VaultClientBuilder {
    base_url: String,
}

#[derive(Debug, Clone)]
pub struct SignatureResponse {
    pub signature: String,
}

#[derive(Debug, Clone)]
pub struct AuthorizationSignatureResponse {
    pub signed_authorization: SignedAuthorization,
}

#[derive(Debug, Clone)]
pub struct SolanaSignatureResponse {
    pub signature: Signature,
}

impl VaultClient {
    pub fn builder(base_url: impl Into<String>) -> VaultClientBuilder {
        VaultClientBuilder {
            base_url: base_url.into(),
        }
    }

    pub fn create_eoa_sign_structured_message_policy(
        allowed_signers: Vec<Address>,
        allowed_chain_ids: Option<Vec<ChainId>>,
        userop_v06_rules: Option<UserOperationV06Rules>,
        userop_v07_rules: Option<UserOperationV07Rules>,
    ) -> Policy {
        Policy {
            allowed_signers,
            allowed_chain_ids,
            userop_v06_rules,
            userop_v07_rules,
        }
    }

    pub fn create_signed_access_token(
        &self,
        access_token: String,
        _additional_policies: Vec<Policy>,
        expiry_timestamp: i64,
    ) -> Result<String, error::VaultError> {
        if access_token.trim().is_empty() {
            return Err(error::VaultError::Other {
                message: "access token cannot be empty".to_string(),
            });
        }

        Ok(format!("{access_token}.signed.{expiry_timestamp}"))
    }

    pub async fn sign_message(
        &self,
        _auth: Auth,
        _message: String,
        _from: Address,
        _chain_id: Option<ChainId>,
        _format: Option<MessageFormat>,
    ) -> Result<SignatureResponse, error::VaultError> {
        Ok(SignatureResponse {
            signature: dummy_hex_signature(),
        })
    }

    pub async fn sign_typed_data(
        &self,
        _auth: Auth,
        _typed_data: TypedData,
        _from: Address,
    ) -> Result<SignatureResponse, error::VaultError> {
        Ok(SignatureResponse {
            signature: dummy_hex_signature(),
        })
    }

    pub async fn sign_transaction(
        &self,
        _auth: Auth,
        _transaction: TypedTransaction,
        _from: Address,
    ) -> Result<SignatureResponse, error::VaultError> {
        Ok(SignatureResponse {
            signature: dummy_hex_signature(),
        })
    }

    pub async fn sign_authorization(
        &self,
        _auth: Auth,
        _from: Address,
        authorization: Authorization,
    ) -> Result<AuthorizationSignatureResponse, error::VaultError> {
        Ok(AuthorizationSignatureResponse {
            signed_authorization: SignedAuthorization::new_unchecked(
                authorization,
                0u8,
                U256::ZERO,
                U256::ZERO,
            ),
        })
    }

    pub async fn sign_structured_message(
        &self,
        _auth: Auth,
        _from: Address,
        _message: vault_types::enclave::encrypted::eoa::StructuredMessageInput,
        _chain_id: Option<ChainId>,
    ) -> Result<SignatureResponse, error::VaultError> {
        Ok(SignatureResponse {
            signature: dummy_hex_signature(),
        })
    }

    pub async fn sign_solana_transaction(
        &self,
        _auth: Auth,
        _transaction: VersionedTransaction,
        _from: Pubkey,
    ) -> Result<SolanaSignatureResponse, error::VaultError> {
        Ok(SolanaSignatureResponse {
            signature: Signature::default(),
        })
    }
}

impl VaultClientBuilder {
    pub async fn build(self) -> Result<VaultClient, error::VaultError> {
        if self.base_url.trim().is_empty() {
            return Err(error::VaultError::Other {
                message: "vault base url cannot be empty".to_string(),
            });
        }

        Ok(VaultClient {
            base_url: self.base_url,
        })
    }
}

fn dummy_hex_signature() -> String {
    let mut signature = String::from("0x");
    signature.push_str(&"00".repeat(65));
    signature
}
