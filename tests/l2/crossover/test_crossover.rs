use ff_genetic_algorithm::{Chain, Crossover, Genome, Value};
use rand::SeedableRng;
use rand::rngs::StdRng;

fn genome(on: bool, current: i32) -> Genome {
    let value = [Value::Switch(on), Value::Range { start: 0, end: 100, current }];
    Genome::new(vec![Chain::new(&value), Chain::new(&value)])
}

#[test]
fn chain_swap_keeps_chains_whole() {
    let (a, b) = (genome(true, 10), genome(false, 90));
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..50 {
        let child = Crossover::ChainSwap.cross(&a, &b, &mut rng);
        assert!(child.chains().iter().all(|c| *c == a.chains()[0] || *c == b.chains()[0]));
    }
}

#[test]
fn value_swap_takes_half_of_the_differences() {
    let (a, b) = (genome(true, 10), genome(false, 90));
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..50 {
        let child = Crossover::ValueSwap.cross(&a, &b, &mut rng);
        assert_eq!(child.differences(&a).len(), 2);
        assert_eq!(child.differences(&b).len(), 2);
    }
}

#[test]
fn blend_stays_near_parents_and_inside_range() {
    let (a, b) = (genome(true, 40), genome(false, 60));
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..200 {
        for value in Crossover::Blend.cross(&a, &b, &mut rng).values().concat() {
            if let Value::Range { start, end, current } = value {
                assert_eq!((start, end), (0, 100));
                assert!((30..=70).contains(&current));
            }
        }
    }
}

#[test]
#[should_panic]
fn different_structures_do_not_cross() {
    let other = Genome::new(vec![Chain::new(&[Value::Switch(true)])]);
    Crossover::Blend.cross(&genome(true, 1), &other, &mut StdRng::seed_from_u64(1));
}

#[test]
fn blend_takes_a_choice_from_one_parent() {
    let genome = |current| Genome::new(vec![Chain::new(&[Value::Choice { count: 8, current }])]);
    let (a, b) = (genome(1), genome(6));
    let mut rng = StdRng::seed_from_u64(1);
    let mut seen = [false; 8];
    for _ in 0..100 {
        if let Value::Choice { count: 8, current } = Crossover::Blend.cross(&a, &b, &mut rng).values()[0][0] {
            seen[current as usize] = true;
        }
    }
    assert_eq!(seen, [false, true, false, false, false, false, true, false]);
}
