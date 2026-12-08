use ff_genetic_algorithm::{Chain, Genome, Mutation, Value};
use rand::SeedableRng;
use rand::rngs::StdRng;

fn genome() -> Genome {
    let mut values = vec![Value::Switch(true); 10];
    values.extend([Value::Range { start: -50, end: 50, current: 0 }; 10]);
    Genome::new(vec![Chain::new(&values)])
}

fn assert_inside(genome: &Genome) {
    for value in genome.values().concat() {
        if let Value::Range { start, end, current } = value {
            assert_eq!((start, end), (-50, 50));
            assert!((start..=end).contains(&current));
        }
    }
}

#[test]
fn mutate_changes_usually_few_sometimes_many() {
    let (base, mut rng) = (genome(), StdRng::seed_from_u64(1));
    let counts: Vec<usize> = (0..1000)
        .map(|_| {
            let child = Mutation::mutate(&base, &mut rng);
            assert_inside(&child);
            child.differences(&base).len()
        })
        .collect();
    assert!(counts.iter().all(|c| (1..=10).contains(c)));
    assert!(counts.iter().filter(|&&c| c <= 2).count() > 500);
    assert!(counts.iter().any(|&c| c >= 8));
}

#[test]
fn scatter_changes_the_given_ratio() {
    let (base, mut rng) = (genome(), StdRng::seed_from_u64(1));
    for _ in 0..100 {
        let child = Mutation::scatter(&base, 0.35, &mut rng);
        assert_inside(&child);
        assert_eq!(child.differences(&base).len(), 7);
    }
}

#[test]
fn random_keeps_structure() {
    let (base, mut rng) = (genome(), StdRng::seed_from_u64(1));
    let child = Mutation::random(&base, &mut rng);
    assert!(child.same_structure(&base));
    assert_inside(&child);
}

#[test]
fn extreme_and_fixed_ranges_are_safe() {
    let base = Genome::new(vec![Chain::new(&[
        Value::Range { start: i32::MIN, end: i32::MAX, current: i32::MAX },
        Value::Range { start: 5, end: 5, current: 5 },
        Value::Range { start: 10, end: 0, current: 99 },
    ])]);
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..500 {
        for child in [Mutation::mutate(&base, &mut rng), Mutation::scatter(&base, 1.0, &mut rng), Mutation::random(&base, &mut rng)] {
            assert_eq!(child.values()[0][1], Value::Range { start: 5, end: 5, current: 5 });
        }
    }
}

#[test]
fn choice_moves_to_any_other_number_evenly() {
    let base = Genome::new(vec![Chain::new(&[Value::Choice { count: 8, current: 0 }])]);
    let mut rng = StdRng::seed_from_u64(1);
    let mut seen = [0; 8];
    for _ in 0..7000 {
        match Mutation::mutate(&base, &mut rng).values()[0][0] {
            Value::Choice { count: 8, current } => seen[current as usize] += 1,
            other => panic!("선택값이 아니다: {other:?}"),
        }
    }
    assert_eq!(seen[0], 0);
    assert!(seen[1..].iter().all(|&n| (800..1200).contains(&n)), "{seen:?}");
}

#[test]
fn choice_keeps_count_and_single_choice_stays() {
    let base = Genome::new(vec![Chain::new(&[
        Value::Choice { count: 1, current: 0 },
        Value::Choice { count: 2, current: 1 },
        Value::Choice { count: 5, current: 4 },
    ])]);
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..500 {
        for child in [Mutation::mutate(&base, &mut rng), Mutation::scatter(&base, 1.0, &mut rng), Mutation::random(&base, &mut rng)] {
            assert!(child.same_structure(&base));
            let counts: Vec<u32> = child.values()[0]
                .iter()
                .map(|v| match *v {
                    Value::Choice { count, current } if current < count => count,
                    other => panic!("잘못된 값: {other:?}"),
                })
                .collect();
            assert_eq!(counts, [1, 2, 5]);
        }
    }
    let scattered = Mutation::scatter(&base, 1.0, &mut rng);
    assert_eq!(scattered.differences(&base), [(0, 1), (0, 2)]);
}
