#![cfg(test)]

use super::*;
use soroban_sdk::{vec, Env, String};

#[test]
fn test_payroll() {
    let env = Env::default();
    let contract_id = env.register(PayrollContract, ());
    let client = PayrollContractClient::new(&env, &contract_id);

    let emp_name = String::from_str(&env, "Alice");

    // Create
    let add_msg = client.add(&emp_name);
    assert_eq!(add_msg, vec![&env, String::from_str(&env, "Added Employee:"), emp_name.clone()]);
    
    // Read
    let read_msg = client.read(&emp_name);
    assert_eq!(read_msg, vec![&env, String::from_str(&env, "Read Employee:"), emp_name.clone()]);

    // Update
    let update_msg = client.update(&emp_name);
    assert_eq!(update_msg, vec![&env, String::from_str(&env, "Updated Employee:"), emp_name.clone()]);

    // Delete
    let remove_msg = client.remove(&emp_name);
    assert_eq!(remove_msg, vec![&env, String::from_str(&env, "Removed Employee:"), emp_name.clone()]);
}
