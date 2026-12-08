use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use crate::l1::genome::Genome;
use crate::l1::lexicase::Lexicase;
use crate::l2::crossover::Crossover;
use crate::l2::mutation::Mutation;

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
    /// 첫 세대는 starts 와, 구조만 같은 랜덤 유전체로 채운다. seed 가 같으면 결과도 같다
    /// starts 는 하나 이상, 유전체 수 이하이고 구조가 모두 같아야 한다
    pub fn new(starts: Vec<Genome>, settings: Settings, seed: u64) -> Self {
        assert!(settings.size > 0, "유전체 수는 1 이상이어야 한다");
        assert!(
            (1..=settings.size).contains(&starts.len()),
            "출발점은 하나 이상이고 유전체 수보다 많을 수 없다"
        );
        assert!(starts.iter().all(|g| g.same_structure(&starts[0])), "출발점의 구조는 모두 같아야 한다");
        let weights = [settings.chain_swap, settings.value_swap, settings.blend, settings.mutation, settings.random];
        assert!(
            weights.iter().all(|w| w.is_finite() && *w >= 0.0) && weights.iter().sum::<f64>() > 0.0,
            "생성방식의 비율은 0 이상이고 하나는 0 보다 커야 한다"
        );
        let mut rng = StdRng::seed_from_u64(seed);
        let mut genomes = starts;
        while genomes.len() < settings.size {
            genomes.push(Mutation::random(&genomes[0], &mut rng));
        }
        let distance = first_distance(&genomes[0]);
        EvolutionPool { settings, genomes, rng, best: Vec::new(), stale: 0, distance }
    }

    pub fn genomes(&self) -> &[Genome] {
        &self.genomes
    }

    /// scores 는 genomes 와 같은 순서의 점수 목록이고 클수록 좋다. 점수마다 최고인 유전체와 가장 고른 유전체는 다음 세대에 남긴다
    pub fn next(&mut self, scores: &[Vec<f64>]) {
        self.next_with(scores, &[]);
    }

    /// next 와 같되 guests 도 다음 세대에 넣는다. guests 는 구조가 같아야 하고, 새로 만들 유전체의 자리에 남는 만큼만 들어간다
    pub fn next_with(&mut self, scores: &[Vec<f64>], guests: &[Genome]) {
        self.check(scores);
        let tops = tops(scores);
        self.track(&tops);
        let mut next = self.keep(&tops, scores);
        for guest in guests {
            assert!(guest.same_structure(&self.genomes[0]), "밖에서 온 유전체도 구조가 같아야 한다");
            if next.len() < self.settings.size && !next.contains(guest) {
                next.push(guest.clone());
            }
        }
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

    /// 점수마다 최고인 유전체와, 점수별 순위를 더해 가장 고른 유전체. 겹치면 한 번만 담는다
    pub fn champions(&self, scores: &[Vec<f64>]) -> Vec<Genome> {
        self.check(scores);
        self.keep(&tops(scores), scores)
    }

    fn check(&self, scores: &[Vec<f64>]) {
        assert_eq!(scores.len(), self.genomes.len(), "유전체마다 점수 목록이 하나씩 있어야 한다");
        let cases = scores[0].len();
        assert!(cases > 0 && scores.iter().all(|s| s.len() == cases), "점수의 개수는 1 이상이고 모두 같아야 한다");
    }

    fn keep(&self, tops: &[(usize, f64)], scores: &[Vec<f64>]) -> Vec<Genome> {
        let mut picked: Vec<usize> = Vec::new();
        for top in tops.iter().map(|t| t.0).chain([balanced(scores)]) {
            if !picked.contains(&top) {
                picked.push(top);
            }
        }
        picked.iter().map(|&i| self.genomes[i].clone()).collect()
    }

    // 점수마다의 최고 기록이 나아졌는지 센다
    fn track(&mut self, tops: &[(usize, f64)]) {
        self.best.resize(tops.len(), f64::NEG_INFINITY);
        let mut improved = false;
        for (best, &(_, high)) in self.best.iter_mut().zip(tops) {
            if high > *best {
                *best = high;
                improved = true;
            }
        }
        if improved {
            self.stale = 0;
        } else {
            self.stale += 1;
            self.distance = (self.distance - 1).max(1);
        }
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

// 점수마다 최고인 유전체의 (순번, 점수)
fn tops(scores: &[Vec<f64>]) -> Vec<(usize, f64)> {
    (0..scores[0].len())
        .map(|case| {
            let (mut top, mut high) = (0, f64::NEG_INFINITY);
            for (i, s) in scores.iter().enumerate() {
                if s[case] > high {
                    (top, high) = (i, s[case]);
                }
            }
            (top, high)
        })
        .collect()
}

// 점수마다의 순위를 더한 값이 가장 작은 유전체의 순번. 점수의 크기는 보지 않는다. NaN 은 가장 나쁜 점수다
fn balanced(scores: &[Vec<f64>]) -> usize {
    let mut sums = vec![0; scores.len()];
    let mut order: Vec<usize> = (0..scores.len()).collect();
    for case in 0..scores[0].len() {
        let column: Vec<f64> = scores.iter().map(|s| if s[case].is_nan() { f64::NEG_INFINITY } else { s[case] }).collect();
        order.sort_by(|&a, &b| column[b].total_cmp(&column[a]));
        let mut rank = 0;
        for (at, &i) in order.iter().enumerate() {
            if at > 0 && column[i] < column[order[at - 1]] {
                rank = at;
            }
            sums[i] += rank;
        }
    }
    (0..sums.len()).min_by_key(|&i| sums[i]).expect("유전체가 없다")
}

fn first_distance(genome: &Genome) -> usize {
    let values: usize = genome.chains().iter().map(|c| c.kinds().len()).sum();
    (values / 4).max(1)
}
