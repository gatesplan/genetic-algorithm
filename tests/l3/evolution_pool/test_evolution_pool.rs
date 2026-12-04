use ff_genetic_algorithm::{Chain, EvolutionPool, Genome, Settings, Value};

const TARGET: [i32; 6] = [3, 977, 512, 40, 731, 250];

fn template() -> Genome {
    let rule = [Value::Switch(false), Value::Range { start: 0, end: 1000, current: 500 }, Value::Range { start: 0, end: 1000, current: 500 }];
    Genome::new(vec![Chain::new(&rule); 3])
}

// 점수 둘: 켜진 기능값의 수, 목표값과의 거리(작을수록 높은 점수)
fn score(genome: &Genome) -> Vec<f64> {
    let (mut on, mut gap, mut i) = (0.0, 0.0, 0);
    for value in genome.values().concat() {
        match value {
            Value::Switch(true) => on += 1.0,
            Value::Switch(false) => {}
            Value::Range { current, .. } => {
                gap += f64::from((current - TARGET[i]).abs());
                i += 1;
            }
        }
    }
    vec![on, -gap]
}

fn best_gap(pool: &EvolutionPool) -> f64 {
    pool.genomes().iter().map(|g| -score(g)[1]).fold(f64::INFINITY, f64::min)
}

#[test]
fn gets_close_to_the_target_and_never_gets_worse() {
    for seed in 0..5 {
        let mut pool = EvolutionPool::new(template(), Settings::default(), seed);
        let start = best_gap(&pool);
        let mut last = start;
        for _ in 0..200 {
            let scores: Vec<Vec<f64>> = pool.genomes().iter().map(score).collect();
            pool.next(&scores);
            assert_eq!(pool.genomes().len(), 100);
            let now = best_gap(&pool);
            assert!(now <= last);
            last = now;
        }
        println!("seed {seed}: {start} -> {last}");
        assert!(last < start / 20.0, "seed {seed}: {start} -> {last}");
    }
}

#[test]
fn same_seed_gives_same_result() {
    let run = || {
        let mut pool = EvolutionPool::new(template(), Settings::default(), 7);
        for _ in 0..10 {
            let scores: Vec<Vec<f64>> = pool.genomes().iter().map(score).collect();
            pool.next(&scores);
        }
        pool.genomes().to_vec()
    };
    assert_eq!(run(), run());
}

#[test]
fn refills_from_the_best_when_stuck() {
    let settings = Settings { size: 20, patience: 3, ..Settings::default() };
    let mut pool = EvolutionPool::new(template(), settings, 1);
    // 첫 세대가 기록을 세우고, 그 뒤 세 번 나아지지 않으면 다시 채운다
    for _ in 0..4 {
        pool.next(&vec![vec![1.0]; 20]);
    }
    let best = &pool.genomes()[0];
    assert_eq!(*best, template());
    assert!(pool.genomes()[1..].iter().all(|g| g.differences(best).len() == 3));
}
