#![no_std]
use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct PingContract;

#[contractimpl]
impl PingContract {
    pub fn ping(env: Env) -> u32 {
        let count = env.storage().instance().get::<_, u32>(&1u32).unwrap_or(0) + 1;
        env.storage().instance().set(&1u32, &count);
        env.storage().instance().get(&2u32).unwrap_or(7)
    }
    pub fn configure(env: Env, reply: u32) {
        env.storage().instance().set(&2u32, &reply);
    }
    pub fn count(env: Env) -> u32 {
        env.storage().instance().get(&1u32).unwrap_or(0)
    }
}
