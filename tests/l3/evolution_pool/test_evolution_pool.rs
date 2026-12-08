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
            Value::Switch(false) | Value::Choice { .. } => {}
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
        let mut pool = EvolutionPool::new(vec![template()], Settings::default(), seed);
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
        let mut pool = EvolutionPool::new(vec![template()], Settings::default(), 7);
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
    let mut pool = EvolutionPool::new(vec![template()], settings, 1);
    // 첫 세대가 기록을 세우고, 그 뒤 세 번 나아지지 않으면 다시 채운다
    for _ in 0..4 {
        pool.next(&vec![vec![1.0]; 20]);
    }
    let best = &pool.genomes()[0];
    assert_eq!(*best, template());
    assert!(pool.genomes()[1..].iter().all(|g| g.differences(best).len() == 3));
}

#[test]
fn first_generation_starts_with_every_given_genome() {
    let other = |current| {
        let rule = [Value::Switch(true), Value::Range { start: 0, end: 1000, current }, Value::Range { start: 0, end: 1000, current }];
        Genome::new(vec![Chain::new(&rule); 3])
    };
    let starts = vec![template(), other(1), other(2)];
    let settings = Settings { size: 10, ..Settings::default() };
    let pool = EvolutionPool::new(starts.clone(), settings.clone(), 1);
    assert_eq!(pool.genomes()[..3], starts);
    assert_eq!(pool.genomes().len(), 10);
    assert!(pool.genomes().iter().all(|g| g.same_structure(&starts[0])));

    // 무리 전체를 출발점으로 주면 그대로 이어 간다
    let whole = pool.genomes().to_vec();
    assert_eq!(EvolutionPool::new(whole.clone(), settings, 2).genomes(), whole);
}

#[test]
#[should_panic]
fn starts_must_share_one_structure() {
    let other = Genome::new(vec![Chain::new(&[Value::Switch(true)])]);
    EvolutionPool::new(vec![template(), other], Settings::default(), 1);
}

#[test]
#[should_panic]
fn starts_cannot_be_empty() {
    EvolutionPool::new(Vec::new(), Settings::default(), 1);
}

// 연산 번호 여섯 개를 맞히는 문제. 번호가 가깝다고 점수가 높지 않다
#[test]
fn finds_unordered_choices() {
    const WANT: [u32; 6] = [7, 0, 3, 5, 1, 6];
    let start = Genome::new(vec![Chain::new(&[Value::Choice { count: 8, current: 4 }; 6])]);
    let score = |g: &Genome| {
        let values = g.values();
        let hits = values[0].iter().zip(WANT).filter(|&(v, want)| matches!(*v, Value::Choice { current, .. } if current == want));
        vec![hits.count() as f64]
    };
    let mut pool = EvolutionPool::new(vec![start], Settings { size: 30, ..Settings::default() }, 3);
    for _ in 0..60 {
        let scores: Vec<Vec<f64>> = pool.genomes().iter().map(score).collect();
        pool.next(&scores);
    }
    assert!(pool.genomes().iter().any(|g| score(g) == [6.0]));
}

#[test]
fn keeps_the_most_even_genome_besides_each_scores_best() {
    let settings = Settings { size: 8, patience: 2, ..Settings::default() };
    let mut pool = EvolutionPool::new(vec![template()], settings, 1);
    // 2번은 어느 점수에서도 최고가 아니지만 두 점수 모두 둘째다
    let scores = |n: usize| -> Vec<Vec<f64>> {
        (0..n).map(|i| match i { 0 => vec![10.0, 0.0], 1 => vec![0.0, 10.0], 2 => vec![9.0, 9.0], 7 => vec![f64::NAN, 5.0], _ => vec![1.0, 5.0] }).collect()
    };
    // 다시 채우는 세대에도 남는다
    for _ in 0..4 {
        let kept = pool.genomes()[..3].to_vec();
        assert_eq!(pool.champions(&scores(8)), kept);
        pool.next(&scores(8));
        assert_eq!(pool.genomes()[..3], kept);
    }
}
