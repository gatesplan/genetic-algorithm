# ff-genetic-algorithm

점수에 따라 유전체를 세대마다 바꿔 가며 진화시키는 러스트 라이브러리.
값의 뜻은 해석하지 않는다. 유전체를 무엇으로 읽고 어떻게 채점할지는 쓰는 쪽이 정한다.

## 설치

```toml
[dependencies]
ff-genetic-algorithm = { git = "https://github.com/gatesplan/genetic-algorithm" }
```

## 쓰는 법

```rust
use ff_genetic_algorithm::{Chain, EvolutionPool, Genome, Settings, Value};

fn main() {
    // 규칙마다 사슬 하나. 사슬에는 값을 순서대로 담는다
    let start = Genome::new(vec![Chain::new(&[
        Value::Switch(false),                               // 기능값: 켜고 끄기
        Value::Range { start: 0, end: 1000, current: 500 }, // 범위값: 시작과 끝 사이의 수
        Value::Choice { count: 8, current: 0 },             // 선택값: 순서 없는 8가지 중 하나
    ])]);

    // 출발점 목록, 설정, 난수 씨앗. 모자란 유전체는 구조가 같은 랜덤 유전체로 채운다
    let mut pool = EvolutionPool::new(vec![start], Settings::default(), 42);
    for _ in 0..100 {
        let scores: Vec<Vec<f64>> = pool.genomes().iter().map(score).collect();
        pool.next(&scores);
    }

    let best = pool.genomes().iter().max_by(|a, b| score(a)[0].total_cmp(&score(b)[0])).unwrap();
    println!("{:?}", best.values());
}

// 유전체마다 점수 목록 하나. 점수는 여러 개여도 되고 클수록 좋다
fn score(genome: &Genome) -> Vec<f64> {
    let mut total = 0.0;
    for value in genome.values().concat() {
        total += match value {
            Value::Switch(on) => f64::from(u8::from(on)),
            Value::Range { current, .. } => -f64::from((current - 777).abs()),
            Value::Choice { current, .. } => f64::from(u8::from(current == 5)),
        };
    }
    vec![total]
}
```

## 진화풀 여러 개

진화풀 여러 개를 따로 진화시키며, 정한 세대마다 각 풀의 점수별 최고 유전체를 옆 풀에 복사한다. 쓰는 법은 진화풀과 같다.

```rust
use ff_genetic_algorithm::{GroupSettings, PoolGroup, Settings};

// 30개짜리 풀 네 개, 10세대마다 옮긴다. 출발점은 풀마다 하나씩 돌아가며 나눠 준다
let settings = GroupSettings { pools: 4, interval: 10, pool: Settings { size: 30, ..Settings::default() } };
let mut group = PoolGroup::new(vec![start], settings, 42);
```

채점 횟수가 같을 때 한 풀보다 늘 낫지는 않다. 점수가 하나이고 봉우리가 여럿인 문제에서는 조금 나았고, 점수가 여러 개인 문제에서는 한 풀이 나았다. 자기 문제에서 둘을 견주어 보고 고른다.

## 알아 둘 것

- 출발점은 여러 개 넣을 수 있고 구조(사슬 수와 자리마다의 값 종류)가 모두 같아야 한다.
- 점수마다 최고인 유전체와, 점수별 순위를 더해 가장 고른 유전체는 다음 세대에 그대로 남는다.
- 설정한 세대 수(`patience`) 동안 나아지지 않으면 최고 유전체들을 바탕으로 무리를 다시 채운다.
- 점수를 여러 개로 쪼갤 수 있으면 쪼개 넘긴다. 규칙을 찾는 시험 문제 둘에서는 하나로 합친 점수보다 잘 찾았다.
- 저장했다가 이어 하려면 `genomes()` 의 값을 저장해 두고, 다시 만든 유전체들을 출발점으로 넣는다.
- 순서 없는 번호(연산 종류, 입력 번호 등)는 범위값이 아니라 선택값으로 둔다. 범위값은 가까운 수로 옮기는 돌연변이와 두 부모 사이에서 고르는 교잡을 받는다.
