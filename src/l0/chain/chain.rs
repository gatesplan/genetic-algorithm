const INT_BITS: usize = i32::BITS as usize;

/// 사슬의 한 자리가 무엇인지
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// 기능값
    Switch,
    /// 범위값
    Range,
}

impl Kind {
    /// 이 자리가 차지하는 비트 수
    pub const fn bit_len(self) -> usize {
        match self {
            Kind::Switch => 1,
            Kind::Range => 3 * INT_BITS,
        }
    }
}

/// 사슬의 한 자리에 담긴 값
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    Switch(bool),
    Range { start: i32, end: i32, current: i32 },
}

impl Value {
    /// 범위값의 현재값이 움직일 수 있는 (작은 끝, 큰 끝). 기능값이면 None
    pub fn bounds(self) -> Option<(i32, i32)> {
        match self {
            Value::Switch(_) => None,
            Value::Range { start, end, .. } => Some((start.min(end), start.max(end))),
        }
    }
}

/// 기능값과 범위값을 순서대로 담은 비트열. 값의 뜻은 해석하지 않는다
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chain {
    kinds: Vec<Kind>,
    bits: Vec<bool>,
}

impl Chain {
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
                        chain.bits.extend((0..INT_BITS).rev().map(|i| (n >> i) & 1 == 1));
                    }
                }
            }
        }
        chain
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
                }
            })
            .collect()
    }
}

fn read_int(bits: &[bool]) -> i32 {
    bits.iter().fold(0, |n, &bit| (n << 1) | i32::from(bit))
}
