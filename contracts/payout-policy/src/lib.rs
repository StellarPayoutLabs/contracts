#![no_std]

use soroban_sdk::{contract, contractimpl, symbol_short, Env, Symbol};

const STATUS_OK: Symbol = symbol_short!("ok");
const STATUS_BLOCK: Symbol = symbol_short!("block");

#[contract]
pub struct PayoutPolicyContract;

#[contractimpl]
impl PayoutPolicyContract {
    // Minimal placeholder policy: payouts over threshold are blocked.
    pub fn evaluate(_env: Env, amount_stroops: i128, threshold_stroops: i128) -> Symbol {
        if amount_stroops > threshold_stroops {
            STATUS_BLOCK
        } else {
            STATUS_OK
        }
    }
}

#[cfg(test)]
mod test {
    use super::{PayoutPolicyContract, PayoutPolicyContractClient};
    use soroban_sdk::{symbol_short, Env};

    #[test]
    fn evaluates_threshold_policy() {
        let env = Env::default();
        let contract_id = env.register(PayoutPolicyContract, ());
        let client = PayoutPolicyContractClient::new(&env, &contract_id);

        let ok = client.evaluate(&100, &1_000);
        let blocked = client.evaluate(&2_000, &1_000);

        assert_eq!(ok, symbol_short!("ok"));
        assert_eq!(blocked, symbol_short!("block"));
    }
}

mod test;
