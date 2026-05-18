#![no_std]
use soroban_sdk::{contract, contractimpl, vec, Env, String, Vec};

#[contract]
pub struct PayrollContract;

#[contractimpl]
impl PayrollContract {
    pub fn add(env: Env, name: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Added Employee:"), name]
    }

    pub fn read(env: Env, name: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Read Employee:"), name]
    }

    pub fn update(env: Env, name: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Updated Employee:"), name]
    }

    pub fn remove(env: Env, name: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Removed Employee:"), name]
    }
}

#[cfg(test)]
mod test;

