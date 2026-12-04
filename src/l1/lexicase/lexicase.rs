use rand::seq::{IndexedRandom, SliceRandom};
use rand::Rng;

/// 점수를 섞은 순서로 하나씩 보며 최고에 못 미치는 개체를 걸러 부모를 고른다 (epsilon-lexicase)
/// 최고와의 차이가 그 점수의 중앙값 절대편차 안이면 남긴다
pub struct Lexicase<'a> {
    scores: &'a [Vec<f64>],
    epsilons: Vec<f64>,
}

impl<'a> Lexicase<'a> {
    /// scores 는 개체마다의 점수 목록. 클수록 좋고 NaN 은 가장 나쁜 점수다
    pub fn new(scores: &'a [Vec<f64>]) -> Self {
        let cases = scores.first().map_or(0, Vec::len);
        let epsilons = (0..cases).map(|case| deviation(scores.iter().map(|s| s[case]))).collect();
        Lexicase { scores, epsilons }
    }

    /// 고른 개체의 순번
    pub fn pick<R: Rng>(&self, rng: &mut R) -> usize {
        let mut left: Vec<usize> = (0..self.scores.len()).collect();
        let mut cases: Vec<usize> = (0..self.epsilons.len()).collect();
        cases.shuffle(rng);
        for case in cases {
            if left.len() == 1 {
                break;
            }
            let score = |i: usize| Some(self.scores[i][case]).filter(|s| !s.is_nan()).unwrap_or(f64::NEG_INFINITY);
            let best = left.iter().map(|&i| score(i)).fold(f64::NEG_INFINITY, f64::max);
            left.retain(|&i| score(i) >= best - self.epsilons[case]);
        }
        *left.choose(rng).expect("고를 개체가 없다")
    }
}

fn deviation(scores: impl Iterator<Item = f64>) -> f64 {
    let scores: Vec<f64> = scores.filter(|s| s.is_finite()).collect();
    if scores.is_empty() {
        return 0.0;
    }
    let middle = median(scores.clone());
    median(scores.iter().map(|s| (s - middle).abs()).collect())
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 1 { values[mid] } else { (values[mid - 1] + values[mid]) / 2.0 }
}
