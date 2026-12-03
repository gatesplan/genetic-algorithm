pub use crate::l0::chain::{Chain, Kind, Value};

/// 유전정보를 담은 구조체. 표현할 규칙마다 사슬을 하나씩 가진다
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Genome {
    chains: Vec<Chain>,
}

impl Genome {
    pub fn new(chains: Vec<Chain>) -> Self {
        Genome { chains }
    }

    pub fn chains(&self) -> &[Chain] {
        &self.chains
    }
}
