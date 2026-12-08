use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use crate::l0::chain::Value;
use crate::l1::genome::Genome;

// 바꿀 개수 k 를 뽑을 확률이 k^-1.5 에 비례한다 (Doerr 등, Fast Genetic Algorithms)
const COUNT_POWER: f64 = 1.5;
// 범위값이 움직이는 거리의 크기. 범위 너비에 대한 비율
const STEP_RATIO: i64 = 10;

/// 유전체 하나의 값을 바꿔 새 유전체를 만든다. 범위값의 시작과 끝, 선택값의 가짓수는 바꾸지 않는다
pub struct Mutation;

impl Mutation {
    /// 대개 한두 개, 가끔 여러 개의 값을 바꾼다. 범위값은 가까운 값으로 옮길 확률이 높고, 선택값은 다른 번호 중에서 고르게 뽑는다
    pub fn mutate<R: Rng>(genome: &Genome, rng: &mut R) -> Genome {
        Self::change(genome, rng, heavy_tailed, nudge)
    }

    /// ratio 만큼의 값을 다른 값으로 바꾼다
    pub fn scatter<R: Rng>(genome: &Genome, ratio: f64, rng: &mut R) -> Genome {
        Self::change(genome, rng, |n, _| ((n as f64 * ratio).round() as usize).clamp(1, n), replace)
    }

    /// 구조만 같고 값은 모두 새로 뽑은 유전체
    pub fn random<R: Rng>(genome: &Genome, rng: &mut R) -> Genome {
        let mut values = genome.values();
        for value in values.iter_mut().flatten() {
            *value = match (*value, value.bounds()) {
                (Value::Range { start, end, .. }, Some((lo, hi))) => {
                    Value::Range { start, end, current: rng.random_range(lo..=hi) }
                }
                (Value::Choice { count, .. }, _) => Value::Choice { count, current: rng.random_range(0..count) },
                _ => Value::Switch(rng.random_bool(0.5)),
            };
        }
        Genome::from_values(&values)
    }

    // 바꿀 수 있는 자리 중 count 개를 골라 edit 으로 바꾼다
    fn change<R: Rng>(
        genome: &Genome,
        rng: &mut R,
        count: impl FnOnce(usize, &mut R) -> usize,
        edit: fn(Value, &mut R) -> Value,
    ) -> Genome {
        let mut values = genome.values();
        let mut spots = Vec::new();
        for (c, chain) in values.iter().enumerate() {
            for (v, value) in chain.iter().enumerate() {
                if !value.is_fixed() {
                    spots.push((c, v));
                }
            }
        }
        if spots.is_empty() {
            return genome.clone();
        }
        let count = count(spots.len(), rng);
        for &mut (c, v) in spots.partial_shuffle(rng, count).0 {
            values[c][v] = edit(values[c][v], rng);
        }
        Genome::from_values(&values)
    }
}

// 1 부터 n 의 절반까지에서 뽑는다
fn heavy_tailed<R: Rng>(n: usize, rng: &mut R) -> usize {
    let max = (n / 2).max(1);
    let weight = |k: usize| (k as f64).powf(-COUNT_POWER);
    let mut left = rng.random::<f64>() * (1..=max).map(weight).sum::<f64>();
    for k in 1..max {
        left -= weight(k);
        if left < 0.0 {
            return k;
        }
    }
    max
}

// 기능값은 뒤집고, 범위값은 기하분포 두 개의 차만큼 옮긴다 (Rudolph, 1994)
fn nudge<R: Rng>(value: Value, rng: &mut R) -> Value {
    edit_current(value, rng, |current, lo, hi, rng| {
        let scale = ((hi - lo) / STEP_RATIO).max(1) as f64;
        let mut step = || ((1.0 - rng.random::<f64>()).ln() / (scale / (1.0 + scale)).ln()) as i64;
        loop {
            let next = current + step() - step();
            if next != current && (lo..=hi).contains(&next) {
                return next;
            }
        }
    })
}

// 기능값은 뒤집고, 범위값은 범위 안의 다른 값에서 고르게 뽑는다
fn replace<R: Rng>(value: Value, rng: &mut R) -> Value {
    edit_current(value, rng, |current, lo, hi, rng| {
        let next = rng.random_range(lo..hi);
        if next >= current { next + 1 } else { next }
    })
}

// pick(현재값, 작은 끝, 큰 끝) 은 범위값에만, lo < hi 일 때만 불린다. 선택값은 다른 번호 중에서 고르게 뽑는다
fn edit_current<R: Rng>(value: Value, rng: &mut R, pick: impl FnOnce(i64, i64, i64, &mut R) -> i64) -> Value {
    match (value, value.bounds()) {
        (Value::Range { start, end, current }, Some((lo, hi))) => {
            let next = pick(i64::from(current.clamp(lo, hi)), i64::from(lo), i64::from(hi), rng);
            Value::Range { start, end, current: next as i32 }
        }
        (Value::Choice { count, current }, _) => {
            let next = rng.random_range(0..count - 1);
            Value::Choice { count, current: if next >= current { next + 1 } else { next } }
        }
        (Value::Switch(on), _) => Value::Switch(!on),
        _ => value,
    }
}
