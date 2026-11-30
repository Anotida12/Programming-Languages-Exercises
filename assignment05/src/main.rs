// Homework 5 — Memoization
// Anotidaishe Chipanga

use std::collections::HashMap;
use std::hash::Hash;
use std::time::Instant;

// ---------------------------------------------------------------------------
// Subtask 1 — memoize (2 pt)
// ---------------------------------------------------------------------------
//
// Returns a closure that remembers every result it has computed.
//
// Why FnMut and not Fn?
// The returned closure owns the `cache` HashMap and has to INSERT new results
// into it whenever it sees a new argument. Inserting changes (mutates) the
// captured cache. A closure that mutates its captured state can only be
// called through `&mut self`, which is exactly what `FnMut` means. `Fn`
// closures are called through `&self` and are not allowed to change what they
// captured, so a memoizing closure cannot be `Fn` (without interior
// mutability like RefCell). That is also why the caller has to write
// `let mut square = memoize(...)`.
fn memoize<K: Eq + Hash + Copy, V: Clone>(f: impl Fn(K) -> V) -> impl FnMut(K) -> V {
    let mut cache: HashMap<K, V> = HashMap::new();
    move |k: K| {
        // entry(k) looks the key up once; or_insert_with only runs f(k)
        // when the key is missing. We clone because the map keeps its copy.
        cache.entry(k).or_insert_with(|| f(k)).clone()
    }
}

// ---------------------------------------------------------------------------
// Subtask 2 — timing a slow function (1 pt)
// ---------------------------------------------------------------------------

fn slow_square(n: u64) -> u64 {
    std::thread::sleep(std::time::Duration::from_secs(1));
    n * n
}

// Result of running `subtask2()`:
//
//   plain slow_square:         ~5 seconds
//   memoize(slow_square):      ~2 seconds
//
// Why: the input [2, 3, 2, 2, 3] has 5 elements, and every call to
// slow_square sleeps 1 second, so the plain version takes 5 × 1 s = 5 s.
// The memoized version only really computes the DISTINCT inputs, 2 and 3
// (1 s each = 2 s). The other three calls (2, 2, 3) are answered from the
// HashMap instantly.
fn subtask2() {
    let input = [2u64, 3, 2, 2, 3];

    let start = Instant::now();
    let plain: Vec<u64> = input.iter().map(|&n| slow_square(n)).collect();
    let plain_time = start.elapsed();
    println!("plain:    {:?} in {:.2?}", plain, plain_time);

    let mut fast_square = memoize(slow_square);
    let start = Instant::now();
    let memo: Vec<u64> = input.iter().map(|&n| fast_square(n)).collect();
    let memo_time = start.elapsed();
    println!("memoized: {:?} in {:.2?}", memo, memo_time);
}

// ---------------------------------------------------------------------------
// Subtask 3 — fib_memo (2 pt)
// ---------------------------------------------------------------------------

#[allow(dead_code)]
fn fib(n: u64) -> u64 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

// Same recursion as `fib`, but every result is looked up in / stored into
// `cache`, so each fib(k) is computed only once: O(n) instead of O(2^n).
fn fib_memo(n: u64, cache: &mut HashMap<u64, u64>) -> u64 {
    if n < 2 {
        return n;
    }
    if let Some(&v) = cache.get(&n) {
        return v;
    }
    let result = fib_memo(n - 1, cache) + fib_memo(n - 2, cache);
    cache.insert(n, result);
    result
}

// Why `memoize(fib)` would NOT make fib(50) fast:
// `memoize` only wraps the OUTER call. Inside `fib`, the recursive calls
// `fib(n - 1)` and `fib(n - 2)` call the original, un-memoized `fib`
// function directly — they never go through the wrapper closure, so they
// never see the cache. The first call memo_fib(50) still does the full
// exponential recursion (minutes); only a second call with exactly 50 would
// be instant. To fix it, the recursion itself has to use the cache, which is
// what `fib_memo` does by passing `cache` down into every recursive call.

// ---------------------------------------------------------------------------

fn main() {
    // Subtask 1 demo: prints "computing 4" and "computing 5" only.
    let mut square = memoize(|n: u64| {
        println!("computing {n}");
        n * n
    });
    square(4);
    square(4);
    square(5);

    // Subtask 2 demo (takes about 7 seconds).
    subtask2();

    // Subtask 3 demo.
    for n in [0, 1, 10, 50, 90] {
        println!("fib_memo({n}) = {}", fib_memo(n, &mut HashMap::new()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn memoize_computes_each_input_once() {
        let calls = Cell::new(0);
        let mut square = memoize(|n: u64| {
            calls.set(calls.get() + 1);
            n * n
        });
        assert_eq!(square(4), 16);
        assert_eq!(square(4), 16);
        assert_eq!(square(5), 25);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn fib_memo_test_cases() {
        let cases = [
            (0, 0),
            (1, 1),
            (10, 55),
            (50, 12586269025),
            (90, 2880067194370816120),
        ];
        for (n, expected) in cases {
            assert_eq!(fib_memo(n, &mut HashMap::new()), expected);
        }
    }

    #[test]
    fn fib_memo_matches_fib() {
        for n in 0..20 {
            assert_eq!(fib_memo(n, &mut HashMap::new()), fib(n));
        }
    }
}
