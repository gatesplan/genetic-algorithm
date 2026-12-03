use ff_genetic_algorithm::{Chain, Kind, Value};

#[test]
fn keeps_values_in_order() {
    let values = [
        Value::Range { start: 5, end: 50, current: 14 },
        Value::Switch(true),
        Value::Switch(false),
        Value::Range { start: i32::MIN, end: i32::MAX, current: -1 },
    ];
    let chain = Chain::new(&values);
    assert_eq!(chain.kinds(), [Kind::Range, Kind::Switch, Kind::Switch, Kind::Range]);
    assert_eq!(chain.values(), values);
}

#[test]
fn stores_start_end_current_as_bits() {
    let chain = Chain::new(&[Value::Switch(true), Value::Range { start: 1, end: 2, current: 3 }]);
    let text: String = chain.bits().iter().map(|&b| if b { '1' } else { '0' }).collect();
    assert_eq!(text, format!("1{:032b}{:032b}{:032b}", 1, 2, 3));
}

#[test]
fn empty_chain_has_no_bits() {
    let chain = Chain::new(&[]);
    assert!(chain.bits().is_empty());
    assert!(chain.values().is_empty());
}
