use ff_genetic_algorithm::{Chain, Genome, Value};

#[test]
fn keeps_one_chain_per_rule_in_order() {
    let first = Chain::new(&[Value::Switch(true)]);
    let second = Chain::new(&[Value::Switch(false), Value::Range { start: 0, end: 10, current: 3 }]);
    let genome = Genome::new(vec![first.clone(), second.clone()]);
    assert_eq!(genome.chains(), [first, second]);
}
