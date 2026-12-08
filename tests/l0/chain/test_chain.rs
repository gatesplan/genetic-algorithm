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

#[test]
fn stores_choice_as_count_and_current() {
    let values = [Value::Choice { count: 8, current: 5 }, Value::Choice { count: u32::MAX, current: u32::MAX - 1 }];
    let chain = Chain::new(&values);
    assert_eq!(chain.kinds(), [Kind::Choice, Kind::Choice]);
    assert_eq!(chain.values(), values);
    let text: String = chain.bits()[..64].iter().map(|&b| if b { '1' } else { '0' }).collect();
    assert_eq!(text, format!("{:032b}{:032b}", 8, 5));
}

#[test]
#[should_panic]
fn choice_current_must_be_below_count() {
    Chain::new(&[Value::Choice { count: 3, current: 3 }]);
}
