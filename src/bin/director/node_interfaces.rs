use hrw_hash::HrwNode;
use serde::Deserialize;

#[derive(Debug, PartialEq, Eq, Hash, Deserialize, Clone)]
pub struct RegistrarNode {
    pub address: String,
    pub capacity: usize,
}

impl HrwNode for RegistrarNode {
    fn capacity(&self) -> usize {
        self.capacity
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Deserialize, Clone)]
pub struct MatcherNode {
    pub address: String,
    pub capacity: usize,
}

impl HrwNode for MatcherNode {
    fn capacity(&self) -> usize {
        self.capacity
    }
}
