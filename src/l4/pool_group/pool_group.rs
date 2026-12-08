use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

pub use crate::l0::chain::{Chain, Kind, Value};
pub use crate::l1::genome::Genome;
pub use crate::l1::lexicase::Lexicase;
pub use crate::l2::crossover::Crossover;
pub use crate::l2::mutation::Mutation;
pub use crate::l3::evolution_pool::{EvolutionPool, Settings};

/// 풀 묶음의 크기와 옮기는 주기
#[derive(Debug, Clone, PartialEq)]
pub struct GroupSettings {
    /// 진화풀 수
    pub pools: usize,
    /// 이만큼의 세대마다 유전체를 옆 풀로 옮긴다
    pub interval: usize,
    /// 진화풀 하나의 설정. size 는 풀 하나의 유전체 수다
    pub pool: Settings,
}

impl Default for GroupSettings {
    fn default() -> Self {
        GroupSettings { pools: 4, interval: 10, pool: Settings::default() }
    }
}

/// 진화풀 여러 개를 따로 진화시키며, 주기마다 각 풀의 점수별 최고 유전체를 옆 풀에 복사한다
pub struct PoolGroup {
    pools: Vec<EvolutionPool>,
    interval: usize,
    generation: usize,
    // k 번째 유전체는 k % 풀 수 번째 풀의 것이다
    genomes: Vec<Genome>,
}

impl PoolGroup {
    /// starts 를 풀마다 하나씩 돌아가며 나눠 준다. 풀 수보다 적으면 처음부터 다시 돌려 모든 풀이 하나 이상 받는다
    /// starts 는 하나 이상, 전체 유전체 수 이하이고 구조가 모두 같아야 한다. seed 가 같으면 결과도 같다
    pub fn new(starts: Vec<Genome>, settings: GroupSettings, seed: u64) -> Self {
        let count = settings.pools;
        assert!(count > 0 && settings.interval > 0, "진화풀 수와 옮기는 주기는 1 이상이어야 한다");
        assert!(!starts.is_empty(), "출발점은 하나 이상이어야 한다");
        assert!(starts.iter().all(|g| g.same_structure(&starts[0])), "출발점의 구조는 모두 같아야 한다");
        let mut rng = StdRng::seed_from_u64(seed);
        let pools = (0..count)
            .map(|p| {
                let own = (p..starts.len().max(count)).step_by(count).map(|k| starts[k % starts.len()].clone());
                EvolutionPool::new(own.collect(), settings.pool.clone(), rng.random())
            })
            .collect();
        let mut group = PoolGroup { pools, interval: settings.interval, generation: 0, genomes: Vec::new() };
        group.gather();
        group
    }

    /// 모든 풀의 유전체
    pub fn genomes(&self) -> &[Genome] {
        &self.genomes
    }

    /// scores 는 genomes 와 같은 순서의 점수 목록이고 클수록 좋다
    pub fn next(&mut self, scores: &[Vec<f64>]) {
        assert_eq!(scores.len(), self.genomes.len(), "유전체마다 점수 목록이 하나씩 있어야 한다");
        let count = self.pools.len();
        let own: Vec<Vec<Vec<f64>>> = (0..count).map(|p| scores.iter().skip(p).step_by(count).cloned().collect()).collect();
        self.generation += 1;
        let moving = count > 1 && self.generation.is_multiple_of(self.interval);
        let best: Vec<Vec<Genome>> = self.pools.iter().zip(&own).map(|(pool, s)| if moving { pool.champions(s) } else { Vec::new() }).collect();
        for (p, pool) in self.pools.iter_mut().enumerate() {
            pool.next_with(&own[p], &best[(p + count - 1) % count]);
        }
        self.gather();
    }

    fn gather(&mut self) {
        let size = self.pools[0].genomes().len();
        self.genomes = (0..size).flat_map(|i| self.pools.iter().map(move |pool| pool.genomes()[i].clone())).collect();
    }
}
