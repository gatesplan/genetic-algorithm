use crate::l0::chain::{Chain, Value};

/// 유전정보를 담은 구조체. 표현할 규칙마다 사슬을 하나씩 가진다
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Genome {
    chains: Vec<Chain>,
}

impl Genome {
    pub fn new(chains: Vec<Chain>) -> Self {
        Genome { chains }
    }

    /// 사슬마다 값 목록을 받아 만든다
    pub fn from_values(values: &[Vec<Value>]) -> Self {
        Genome::new(values.iter().map(|chain| Chain::new(chain)).collect())
    }

    pub fn chains(&self) -> &[Chain] {
        &self.chains
    }

    /// 사슬마다의 값 목록
    pub fn values(&self) -> Vec<Vec<Value>> {
        self.chains.iter().map(Chain::values).collect()
    }

    /// 사슬 수와 자리마다의 종류가 같은지
    pub fn same_structure(&self, other: &Genome) -> bool {
        self.chains.len() == other.chains.len()
            && self.chains.iter().zip(&other.chains).all(|(a, b)| a.kinds() == b.kinds())
    }

    /// 구조가 같은 두 유전체에서 값이 서로 다른 자리 (사슬 순번, 값 순번)
    pub fn differences(&self, other: &Genome) -> Vec<(usize, usize)> {
        let mut spots = Vec::new();
        for (c, (a, b)) in self.chains.iter().zip(&other.chains).enumerate() {
            let mut at = 0;
            for (v, kind) in a.kinds().iter().enumerate() {
                let end = at + kind.bit_len();
                if a.bits()[at..end] != b.bits()[at..end] {
                    spots.push((c, v));
                }
                at = end;
            }
        }
        spots
    }
}
