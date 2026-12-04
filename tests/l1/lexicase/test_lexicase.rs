use ff_genetic_algorithm::Lexicase;
use rand::SeedableRng;
use rand::rngs::StdRng;

fn picked(scores: &[Vec<f64>]) -> Vec<usize> {
    let (lexicase, mut rng) = (Lexicase::new(scores), StdRng::seed_from_u64(1));
    let mut picked: Vec<usize> = (0..300).map(|_| lexicase.pick(&mut rng)).collect();
    picked.sort();
    picked.dedup();
    picked
}

#[test]
fn specialists_of_each_score_are_picked() {
    let mut scores = vec![vec![10.0, 0.0], vec![0.0, 10.0]];
    scores.extend((0..8).map(|i| vec![i as f64 / 10.0, i as f64 / 10.0]));
    assert_eq!(picked(&scores), [0, 1]);
}

#[test]
fn nan_is_the_worst_score() {
    assert_eq!(picked(&[vec![f64::NAN], vec![1.0], vec![f64::NAN]]), [1]);
    assert_eq!(picked(&[vec![f64::NAN], vec![f64::NAN]]), [0, 1]);
}
