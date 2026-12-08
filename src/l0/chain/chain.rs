const INT_BITS: usize = i32::BITS as usize;

/// 사슬의 한 자리가 무엇인지
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// 기능값
    Switch,
    /// 범위값
    Range,
    /// 선택값
    Choice,
}

impl Kind {
    /// 이 자리가 차지하는 비트 수
    pub const fn bit_len(self) -> usize {
        match self {
            Kind::Switch => 1,
            Kind::Range => 3 * INT_BITS,
            Kind::Choice => 2 * INT_BITS,
        }
    }
}

/// 사슬의 한 자리에 담긴 값
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    Switch(bool),
    Range { start: i32, end: i32, current: i32 },
    /// 순서 없는 count 가지 중 하나. current 는 0 부터 센 번호다
    Choice { count: u32, current: u32 },
}

impl Value {
    /// 범위값의 현재값이 움직일 수 있는 (작은 끝, 큰 끝). 범위값이 아니면 None
    pub fn bounds(self) -> Option<(i32, i32)> {
        match self {
            Value::Range { start, end, .. } => Some((start.min(end), start.max(end))),
            _ => None,
        }
    }

    /// 다른 값으로 바꿀 수 없는지. 시작과 끝이 같은 범위값, 한 가지뿐인 선택값
    pub fn is_fixed(self) -> bool {
        match self {
            Value::Switch(_) => false,
            Value::Range { start, end, .. } => start == end,
            Value::Choice { count, .. } => count == 1,
        }
    }
}

/// 기능값, 범위값, 선택값을 순서대로 담은 비트열. 값의 뜻은 해석하지 않는다
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chain {
    kinds: Vec<Kind>,
    bits: Vec<bool>,
}

impl Chain {
    /// 선택값의 현재값은 가짓수보다 작아야 한다
    pub fn new(values: &[Value]) -> Self {
        let mut chain = Chain { kinds: Vec::with_capacity(values.len()), bits: Vec::new() };
        for &value in values {
            match value {
                Value::Switch(on) => {
                    chain.kinds.push(Kind::Switch);
                    chain.bits.push(on);
                }
                Value::Range { start, end, current } => {
                    chain.kinds.push(Kind::Range);
                    for n in [start, end, current] {
                        chain.write_int(n as u32);
                    }
                }
                Value::Choice { count, current } => {
                    assert!(current < count, "선택값의 현재값은 가짓수보다 작아야 한다");
                    chain.kinds.push(Kind::Choice);
                    for n in [count, current] {
                        chain.write_int(n);
                    }
                }
            }
        }
        chain
    }

    fn write_int(&mut self, n: u32) {
        self.bits.extend((0..INT_BITS).rev().map(|i| (n >> i) & 1 == 1));
    }

    /// 자리마다의 종류. 비트열을 어디서 끊어 읽을지 정한다
    pub fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    pub fn bits(&self) -> &[bool] {
        &self.bits
    }

    /// 비트열을 구조대로 끊어 읽은 값
    pub fn values(&self) -> Vec<Value> {
        let mut rest = self.bits.as_slice();
        self.kinds
            .iter()
            .map(|kind| {
                let (bits, tail) = rest.split_at(kind.bit_len());
                rest = tail;
                match kind {
                    Kind::Switch => Value::Switch(bits[0]),
                    Kind::Range => Value::Range {
                        start: read_int(&bits[..INT_BITS]),
                        end: read_int(&bits[INT_BITS..2 * INT_BITS]),
                        current: read_int(&bits[2 * INT_BITS..]),
                    },
                    Kind::Choice => Value::Choice {
                        count: read_int(&bits[..INT_BITS]) as u32,
                        current: read_int(&bits[INT_BITS..]) as u32,
                    },
                }
            })
            .collect()
    }
}

fn read_int(bits: &[bool]) -> i32 {
    bits.iter().fold(0, |n, &bit| (n << 1) | i32::from(bit))
}
