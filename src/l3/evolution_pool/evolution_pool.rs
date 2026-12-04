use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

pub use crate::l0::chain::{Chain, Kind, Value};
pub use crate::l1::genome::Genome;
pub use crate::l2::crossover::Crossover;
pub use crate::l1::lexicase::Lexicase;
pub use crate::l2::mutation::Mutation;

// 진화가 멈췄을 때 바꾸는 값의 비율 (Eshelman, CHC)
const RESTART_RATIO: f64 = 0.35;
// 충분히 다른 짝을 찾아보는 횟수
const MATE_TRIES: usize = 10;

/// 진화풀의 크기와 생성방식별 비율
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// 유전체 수
    pub size: usize,
    /// 생성방식을 고를 비율. 합이 1 일 필요는 없다
    pub chain_swap: f64,
    pub value_swap: f64,
    pub blend: f64,
    pub mutation: f64,
    pub random: f64,
    /// 이만큼의 세대 동안 나아지지 않으면 풀을 다시 채운다
    pub patience: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { size: 100, chain_swap: 0.2, value_swap: 0.2, blend: 0.2, mutation: 0.3, random: 0.1, patience: 20 }
    }
}

/// 유전체 목록을 관리하며, 점수를 받아 다음 세대로 바꾼다
pub struct EvolutionPool {
    settings: Settings,
    genomes: Vec<Genome>,
    rng: StdRng,
    best: Vec<f64>,
    stale: usize,
    // 교잡할 두 부모가 서로 달라야 하는 값의 수
    distance: usize,
}

impl EvolutionPool {
    /// 첫 세대는 template 과, 구조만 같은 랜덤 유전체로 채운다. seed 가 같으면 결과도 같다
    pub fn new(template: Genome, settings: Settings, seed: u64) -> Self {
        assert!(settings.size > 0, "유전체 수는 1 이상이어야 한다");
        let weights = [settings.chain_swap, settings.value_swap, settings.blend, settings.mutation, settings.random];
        assert!(
            weights.iter().all(|w| w.is_finite() && *w >= 0.0) && weights.iter().sum::<f64>() > 0.0,
            "생성방식의 비율은 0 이상이고 하나는 0 보다 커야 한다"
        );
        let mut rng = StdRng::seed_from_u64(seed);
        let mut genomes = vec![template];
        while genomes.len() < settings.size {
            genomes.push(Mutation::random(&genomes[0], &mut rng));
        }
        let distance = first_distance(&genomes[0]);
        EvolutionPool { settings, genomes, rng, best: Vec::new(), stale: 0, distance }
    }

    pub fn genomes(&self) -> &[Genome] {
        &self.genomes
    }

    /// scores 는 genomes 와 같은 순서의 점수 목록이고 클수록 좋다. 점수마다 최고인 유전체는 다음 세대에 남긴다
    pub fn next(&mut self, scores: &[Vec<f64>]) {
        assert_eq!(scores.len(), self.genomes.len(), "유전체마다 점수 목록이 하나씩 있어야 한다");
        let cases = scores[0].len();
        assert!(cases > 0 && scores.iter().all(|s| s.len() == cases), "점수의 개수는 1 이상이고 모두 같아야 한다");

        let champions = self.champions(scores);
        let mut next: Vec<Genome> = champions.iter().map(|&i| self.genomes[i].clone()).collect();
        if self.stale >= self.settings.patience.max(1) {
            let kept = next.len();
            while next.len() < self.settings.size {
                let child = Mutation::scatter(&next[next.len() % kept], RESTART_RATIO, &mut self.rng);
                next.push(child);
            }
            self.stale = 0;
            self.distance = first_distance(&next[0]);
        } else {
            let parents = Lexicase::new(scores);
            while next.len() < self.settings.size {
                let child = self.breed(&parents);
                next.push(child);
            }
        }
        self.genomes = next;
    }

    // 점수마다 최고인 유전체의 순번(겹치면 한 번). 최고 기록이 나아졌는지도 함께 센다
    fn champions(&mut self, scores: &[Vec<f64>]) -> Vec<usize> {
        let cases = scores[0].len();
        self.best.resize(cases, f64::NEG_INFINITY);
        let mut champions = Vec::new();
        let mut improved = false;
        for case in 0..cases {
            let (mut top, mut high) = (0, f64::NEG_INFINITY);
            for (i, s) in scores.iter().enumerate() {
                if s[case] > high {
                    (top, high) = (i, s[case]);
                }
            }
            if high > self.best[case] {
                self.best[case] = high;
                improved = true;
            }
            if !champions.contains(&top) {
                champions.push(top);
            }
        }
        champions.truncate(self.settings.size);
        if improved {
            self.stale = 0;
        } else {
            self.stale += 1;
            self.distance = (self.distance - 1).max(1);
        }
        champions
    }

    fn breed(&mut self, parents: &Lexicase) -> Genome {
        let s = &self.settings;
        let methods = [
            (Some(Crossover::ChainSwap), s.chain_swap),
            (Some(Crossover::ValueSwap), s.value_swap),
            (Some(Crossover::Blend), s.blend),
            (None, s.mutation),
        ];
        let total = methods.iter().map(|m| m.1).sum::<f64>() + s.random;
        let mut left = self.rng.random::<f64>() * total;
        let first = parents.pick(&mut self.rng);
        for (method, weight) in methods {
            left -= weight;
            if left < 0.0 {
                return match method {
                    Some(crossover) => self.cross(crossover, first, parents),
                    None => Mutation::mutate(&self.genomes[first], &mut self.rng),
                };
            }
        }
        Mutation::random(&self.genomes[first], &mut self.rng)
    }

    // 충분히 다른 짝이 없거나 자식이 부모와 같으면 돌연변이로 대신한다
    fn cross(&mut self, crossover: Crossover, first: usize, parents: &Lexicase) -> Genome {
        for _ in 0..MATE_TRIES {
            let second = parents.pick(&mut self.rng);
            let (a, b) = (&self.genomes[first], &self.genomes[second]);
            if a.differences(b).len() >= self.distance {
                let child = crossover.cross(a, b, &mut self.rng);
                if child != *a && child != *b {
                    return child;
                }
            }
        }
        Mutation::mutate(&self.genomes[first], &mut self.rng)
    }
}

fn first_distance(genome: &Genome) -> usize {
    let values: usize = genome.chains().iter().map(|c| c.kinds().len()).sum();
    (values / 4).max(1)
}
