use alloy::primitives::{Address, ChainId};
use serde::{Deserialize, Serialize};

pub mod enclave {
    pub mod auth {
        use serde::{Deserialize, Serialize};

        #[derive(Debug, Clone, Serialize, Deserialize)]
        #[serde(tag = "type", rename_all = "camelCase")]
        pub enum Auth {
            AccessToken { access_token: String },
        }
    }

    pub mod encrypted {
        pub mod eoa {
            use serde::{Deserialize, Serialize};

            use crate::userop::{UserOperationV06Input, UserOperationV07Input};

            #[derive(Debug, Clone, Copy, Serialize, Deserialize)]
            #[serde(rename_all = "lowercase")]
            pub enum MessageFormat {
                Text,
                Hex,
            }

            #[derive(Debug, Clone, Serialize, Deserialize)]
            #[serde(tag = "type", rename_all = "camelCase")]
            pub enum StructuredMessageInput {
                UserOperationV06Input(UserOperationV06Input),
                UserOperationV07Input(UserOperationV07Input),
            }
        }
    }
}

pub mod userop {
    use alloy::primitives::{Address, Bytes, U256};
    use serde::{Deserialize, Serialize};

    use crate::Rule;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UserOperationV06Input {
        pub call_data: Bytes,
        pub init_code: Bytes,
        pub nonce: U256,
        pub pre_verification_gas: U256,
        pub max_fee_per_gas: U256,
        pub verification_gas_limit: U256,
        pub sender: Address,
        pub paymaster_and_data: Bytes,
        pub signature: Bytes,
        pub call_gas_limit: U256,
        pub max_priority_fee_per_gas: U256,
        pub entrypoint: Address,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UserOperationV07Input {
        pub call_data: Bytes,
        pub nonce: U256,
        pub pre_verification_gas: U256,
        pub max_fee_per_gas: U256,
        pub verification_gas_limit: U256,
        pub sender: Address,
        pub paymaster_data: Bytes,
        pub factory: Address,
        pub factory_data: Bytes,
        pub paymaster_post_op_gas_limit: U256,
        pub paymaster_verification_gas_limit: U256,
        pub signature: Bytes,
        pub call_gas_limit: U256,
        pub max_priority_fee_per_gas: U256,
        pub paymaster: Address,
        pub entrypoint: Address,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UserOperationV06Rules {
        pub nonce: Option<Rule>,
        pub call_data: Option<Rule>,
        pub sender: Option<Rule>,
        pub init_code: Option<Rule>,
        pub call_gas_limit: Option<Rule>,
        pub verification_gas_limit: Option<Rule>,
        pub pre_verification_gas: Option<Rule>,
        pub max_fee_per_gas: Option<Rule>,
        pub max_priority_fee_per_gas: Option<Rule>,
        pub paymaster_and_data: Option<Rule>,
        pub chain_id: Option<Rule>,
        pub entrypoint: Option<Rule>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UserOperationV07Rules {
        pub nonce: Option<Rule>,
        pub call_data: Option<Rule>,
        pub sender: Option<Rule>,
        pub call_gas_limit: Option<Rule>,
        pub verification_gas_limit: Option<Rule>,
        pub pre_verification_gas: Option<Rule>,
        pub max_fee_per_gas: Option<Rule>,
        pub max_priority_fee_per_gas: Option<Rule>,
        pub factory: Option<Rule>,
        pub factory_data: Option<Rule>,
        pub paymaster: Option<Rule>,
        pub paymaster_data: Option<Rule>,
        pub paymaster_verification_gas_limit: Option<Rule>,
        pub paymaster_post_op_gas_limit: Option<Rule>,
        pub chain_id: Option<Rule>,
        pub entrypoint: Option<Rule>,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegexRule {
    pub pattern: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Rule {
    Regex(RegexRule),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub allowed_signers: Vec<Address>,
    pub allowed_chain_ids: Option<Vec<ChainId>>,
    pub userop_v06_rules: Option<userop::UserOperationV06Rules>,
    pub userop_v07_rules: Option<userop::UserOperationV07Rules>,
}
