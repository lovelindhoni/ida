use hrw_hash::{HrwNode, HrwNodes};
use serde_json::json;

pub fn error_response_helper(error_message: &str) -> serde_json::Value {
    json!({
        "error": error_message
    })
}

pub fn success_response_helper(address: &str) -> serde_json::Value {
    // just to represent null value, the address is passed as an empty string
    if address.is_empty() {
        json!({
            "address": null
        })
    } else {
        json!({
            "address": address
        })
    }
}

pub fn calculate_primary_node<T, U>(nodes: Vec<T>, key: U) -> Option<T>
where
    T: HrwNode + Clone,
    U: std::hash::Hash,
{
    let hashed_nodes = HrwNodes::new(nodes);
    hashed_nodes.sorted(&key).next().cloned()
}
