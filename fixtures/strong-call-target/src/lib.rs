#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Symbol, Vec};

#[contract]
pub struct RouterContract;

#[contractimpl]
impl RouterContract {
    pub fn route(env: Env, primary: Address, alternate: Address) -> u32 {
        let _ = alternate;
        env.invoke_contract::<u32>(&primary, &Symbol::new(&env, "ping"), Vec::new(&env))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ping::{PingContract, PingContractClient};
    #[test]
    fn routes_to_expected_contract() {
        let env = Env::default();
        let primary = env.register(PingContract, ());
        let alternate = env.register(PingContract, ());
        let first = PingContractClient::new(&env, &primary);
        let second = PingContractClient::new(&env, &alternate);
        first.configure(&17);
        second.configure(&23);
        let router = env.register(RouterContract, ());
        let client = RouterContractClient::new(&env, &router);
        assert_eq!(client.route(&primary, &alternate), 17);
        assert_eq!(first.count(), 1);
        assert_eq!(second.count(), 0);
        assert_eq!(client.route(&alternate, &primary), 23);
        assert_eq!(first.count(), 1);
        assert_eq!(second.count(), 1);
    }
}
