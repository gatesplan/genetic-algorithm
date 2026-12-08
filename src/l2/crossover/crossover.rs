use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use crate::l0::chain::Value;
use crate::l1::genome::Genome;

/// 두 부모의 값을 섞어 새 유전체를 만드는 방식
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crossover {
    /// 사슬마다 한쪽 부모의 것을 통째로 받는다
    ChainSwap,
    /// 서로 다른 값 중 절반을 다른 부모의 것으로 바꾼다
    ValueSwap,
    /// 범위값의 현재값을 두 부모의 값 사이나 그 근처에서 새로 고른다. 기능값과 선택값은 한쪽 부모의 것을 받는다
    Blend,
}

impl Crossover {
    /// 두 부모는 구조가 같아야 한다
    pub fn cross<R: Rng>(self, a: &Genome, b: &Genome, rng: &mut R) -> Genome {
        assert!(a.same_structure(b), "구조가 다른 유전체는 교잡할 수 없다");
        match self {
            Crossover::ChainSwap => Genome::new(
                a.chains()
                    .iter()
                    .zip(b.chains())
                    .map(|(x, y)| if rng.random_bool(0.5) { x.clone() } else { y.clone() })
                    .collect(),
            ),
            Crossover::ValueSwap => {
                let (mut values, other) = (a.values(), b.values());
                let mut spots = a.differences(b);
                let half = spots.len() / 2;
                for &mut (c, v) in spots.partial_shuffle(rng, half).0 {
                    values[c][v] = other[c][v];
                }
                Genome::from_values(&values)
            }
            Crossover::Blend => {
                let (mut values, other) = (a.values(), b.values());
                for (x, &y) in values.iter_mut().flatten().zip(other.iter().flatten()) {
                    *x = blend(*x, y, rng);
                }
                Genome::from_values(&values)
            }
        }
    }
}

// 두 현재값의 간격의 절반만큼 양쪽으로 넓힌 구간에서 고른다. 시작과 끝은 넘지 않는다
fn blend<R: Rng>(x: Value, y: Value, rng: &mut R) -> Value {
    match (x, y, x.bounds()) {
        (Value::Range { start, end, current: p }, Value::Range { current: q, .. }, Some((lo, hi))) => {
            let (p, q, lo, hi) = (i64::from(p), i64::from(q), i64::from(lo), i64::from(hi));
            let margin = (p - q).abs() / 2;
            let from = (p.min(q) - margin).clamp(lo, hi);
            let to = (p.max(q) + margin).clamp(lo, hi);
            Value::Range { start, end, current: rng.random_range(from..=to) as i32 }
        }
        _ => if rng.random_bool(0.5) { x } else { y },
    }
}
