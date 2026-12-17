//! Toy context-keyed preference cache, not a Soar implementation.
use std::collections::BTreeMap;
type Context = (usize, usize);
type Cache = BTreeMap<Context, usize>;

fn choose(cache: &mut Cache, context: Context, learn: bool) -> (usize, usize) {
    if learn {
        if let Some(&value) = cache.get(&context) {
            return (value, 0);
        }
    }
    let winner = usize::from(context.0 != context.1);
    if learn {
        cache.insert(context, winner);
    }
    (winner, 1)
}

fn tests() {
    let mut checked = 0;
    for mask in 0..16 {
        for (i, action) in [0, 1, 1, 0].into_iter().enumerate() {
            let mut cache = Cache::new();
            for k in 0..4 {
                if mask & (1 << k) != 0 {
                    choose(&mut cache, (k / 2, k % 2), true);
                }
            }
            let context = (i / 2, i % 2);
            let expected = (action, usize::from(mask & (1 << i) == 0));
            assert_eq!(choose(&mut cache, context, true), expected);
            assert_eq!(choose(&mut cache, context, true), (action, 0));
            assert_eq!(choose(&mut cache, context, false), (action, 1));
            checked += 1;
        }
    }
    println!("{checked} context/cache comparisons passed");
}

fn main() {
    if std::env::args().skip(1).eq(["--test"]) {
        tests();
    } else {
        let mut cache = Cache::new();
        for context in [(0, 1), (0, 1), (1, 1)] {
            let (action, probes) = choose(&mut cache, context, true);
            let (_, baseline) = choose(&mut cache, context, false);
            println!("context={}{} action={action} probes={probes} baseline={baseline}", context.0, context.1);
        }
    }
}
