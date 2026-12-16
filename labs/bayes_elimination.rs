//! Exact binary variable elimination for A,B -> Warning -> Log.
const N: usize = 4;
const W: usize = 1 << N;
const CPTS: [(usize, &[u64]); N] = [(1, &[2]), (2, &[3]), (7, &[0, 10, 10, 10]), (12, &[1, 8])];
type Factor = (usize, [u64; W]);

fn worlds(scope: usize) -> impl Iterator<Item = usize> {
    (0..W).filter(move |&w| w & scope == w)
}

fn project(world: usize, scope: usize) -> usize {
    (0..N).filter(|v| scope >> v & 1 != 0).enumerate()
        .map(|(i, v)| (world >> v & 1) << i).sum()
}

fn eliminate(query: usize, evidence: [i8; N]) -> [u64; 2] {
    let mut factors: Vec<Factor> = Vec::new();
    for (v, (scope, probs)) in CPTS.iter().copied().enumerate() {
        let bit = 1 << v;
        let mut table = [0; W];
        for w in worlds(scope) {
            let p = probs[project(w, scope ^ bit)];
            table[w] = if w & bit != 0 { p } else { 10 - p };
        }
        factors.push((scope, table));
    }
    for (v, e) in evidence.iter().enumerate() {
        if *e != -1 {
            let bit = 1 << v;
            let mut table = [0; W];
            table[(*e as usize) * bit] = 1;
            factors.push((bit, table));
        }
    }
    for v in 0..N {
        if v == query { continue; }
        let bit = 1 << v;
        let (bucket, rest): (Vec<_>, Vec<_>) = factors.into_iter().partition(|(s, _)| s & bit != 0);
        factors = rest;
        let scope = bucket.iter().fold(0, |s, (a, _)| s | a) ^ bit;
        let mut table = [0; W];
        for w in worlds(scope) {
            table[w] = [w, w | bit].into_iter().map(|a|
                bucket.iter().map(|(s, t)| t[a & s]).product::<u64>()).sum();
        }
        factors.push((scope, table));
    }
    [0, 1 << query].map(|w| factors.iter().map(|(s, t)| t[w & s]).product())
}

fn enumerate_joint(query: usize, evidence: [i8; N]) -> [u64; 2] {
    let mut masses = [0, 0];
    for a in 0..2 {
        for b in 0..2 {
            for log in 0..2 {
                let warning = a | b;
                let state = [a, b, warning, log];
                if evidence.iter().zip(state).any(|(&e, x)| e != -1 && e as usize != x) {
                    continue;
                }
                let log_weight = match (warning, log) {
                    (0, 0) => 9, (0, 1) => 1, (1, 0) => 2, _ => 8,
                };
                masses[state[query]] += [8, 2][a] * [7, 3][b] * 10 * log_weight;
            }
        }
    }
    masses
}

fn posterior(query: usize, evidence: [i8; N]) -> Option<f64> {
    let [f, t] = eliminate(query, evidence);
    (f + t != 0).then(|| t as f64 / (f + t) as f64)
}

fn run_tests() {
    for code in 0..81 {
        let mut n = code;
        let evidence = std::array::from_fn(|_| {
            let e = n % 3 - 1;
            n /= 3;
            e
        });
        for query in 0..N {
            assert_eq!(eliminate(query, evidence), enumerate_joint(query, evidence));
        }
    }
    assert_eq!(posterior(0, [1, 1, 0, -1]), None);
    assert_eq!(posterior(0, [1, -1, 1, -1]), Some(1.0));
    println!("324 exact comparisons passed");
}

fn main() {
    if std::env::args().skip(1).eq(["--test"]) {
        run_tests();
    } else {
        for (label, e) in [("prior", [-1, -1, -1, -1]),
                           ("warning", [-1, -1, 1, -1]),
                           ("warning, B present", [-1, 1, 1, -1])] {
            println!("{label}: P(A=1) = {:.6}", posterior(0, e).unwrap());
        }
    }
}
