use ff_genetic_algorithm::{Chain, Genome, GroupSettings, PoolGroup, Settings, Value};

fn genome(currents: [i32; 4]) -> Genome {
    Genome::new(vec![Chain::new(&currents.map(|current| Value::Range { start: 0, end: 1_000_000, current }))])
}

// 점수는 값의 합. 클수록 좋다
fn score(genome: &Genome) -> Vec<f64> {
    let values = genome.values();
    let sum = values[0].iter().map(|v| if let Value::Range { current, .. } = *v { f64::from(current) } else { 0.0 });
    vec![sum.sum()]
}

fn settings(pools: usize, size: usize, interval: usize) -> GroupSettings {
    GroupSettings { pools, interval, pool: Settings { size, ..Settings::default() } }
}

fn pool_of(group: &PoolGroup, pool: usize, pools: usize) -> Vec<Genome> {
    group.genomes().iter().skip(pool).step_by(pools).cloned().collect()
}

#[test]
fn deals_starts_to_pools_in_turn() {
    let starts = vec![genome([1; 4]), genome([2; 4]), genome([3; 4])];
    let group = PoolGroup::new(starts.clone(), settings(4, 5, 10), 1);
    assert_eq!(group.genomes().len(), 20);
    assert_eq!(group.genomes()[..4], [starts[0].clone(), starts[1].clone(), starts[2].clone(), starts[0].clone()]);

    let many: Vec<Genome> = (0..6).map(|n| genome([n; 4])).collect();
    let group = PoolGroup::new(many.clone(), settings(4, 5, 10), 1);
    assert_eq!(group.genomes()[..6], many);
}

#[test]
fn whole_group_given_as_starts_continues_as_it_was() {
    let mut group = PoolGroup::new(vec![genome([5; 4])], settings(3, 6, 2), 1);
    for _ in 0..5 {
        let scores: Vec<Vec<f64>> = group.genomes().iter().map(score).collect();
        group.next(&scores);
    }
    let saved = group.genomes().to_vec();
    assert_eq!(PoolGroup::new(saved.clone(), settings(3, 6, 2), 9).genomes(), saved);
}

#[test]
fn copies_each_pools_best_to_the_next_pool_on_schedule() {
    for (interval, moved) in [(1, true), (1000, false)] {
        let mut group = PoolGroup::new(vec![genome([500_000; 4])], settings(3, 8, interval), 1);
        let scores: Vec<Vec<f64>> = group.genomes().iter().map(score).collect();
        let best: Vec<Genome> = (0..3)
            .map(|p| pool_of(&group, p, 3).into_iter().max_by(|a, b| score(a)[0].total_cmp(&score(b)[0])).unwrap())
            .collect();
        group.next(&scores);
        assert_eq!(group.genomes().len(), 24);
        for p in 0..3 {
            let now = pool_of(&group, p, 3);
            assert!(now.contains(&best[p]));
            assert_eq!(now.contains(&best[(p + 2) % 3]), moved, "interval {interval}, pool {p}");
        }
    }
}

#[test]
fn one_pool_group_is_the_same_as_one_pool() {
    let mut group = PoolGroup::new(vec![genome([7; 4])], settings(1, 10, 1), 3);
    for _ in 0..30 {
        let scores: Vec<Vec<f64>> = group.genomes().iter().map(score).collect();
        let before = group.genomes().iter().map(|g| score(g)[0]).fold(f64::MIN, f64::max);
        group.next(&scores);
        assert_eq!(group.genomes().len(), 10);
        assert!(group.genomes().iter().map(|g| score(g)[0]).fold(f64::MIN, f64::max) >= before);
    }
}

#[test]
fn same_seed_gives_same_result() {
    let run = |seed| {
        let mut group = PoolGroup::new(vec![genome([7; 4])], settings(3, 10, 2), seed);
        for _ in 0..10 {
            let scores: Vec<Vec<f64>> = group.genomes().iter().map(score).collect();
            group.next(&scores);
        }
        group.genomes().to_vec()
    };
    assert_eq!(run(7), run(7));
    assert_ne!(run(7), run(8));
}

#[test]
#[should_panic]
fn starts_must_share_one_structure() {
    let other = Genome::new(vec![Chain::new(&[Value::Switch(true)])]);
    PoolGroup::new(vec![genome([1; 4]), other], settings(2, 5, 1), 1);
}
