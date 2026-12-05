//! Memoization helpers (local cache — not a global `cached` crate).
//!
//! - [`memo`] — non-recursive pure `key → value`
//! - [`memo_rec`] — recursive; call `recur(k)` so subproblems hit the cache
//!
//! ```
//! use mckey_lib::{memo, memo_rec};
//!
//! let fib = memo_rec(|fib, n: u64| {
//!     if n <= 1 {
//!         n
//!     } else {
//!         fib(n - 1) + fib(n - 2)
//!     }
//! });
//! assert_eq!(fib(10), 55);
//!
//! let double = memo(|n: i32| n * 2);
//! assert_eq!(double(21), 42);
//! ```

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;
use std::rc::Rc;

/// Memoize a **non-recursive** pure function `key → value`.
pub fn memo<K, V, F>(f: F) -> impl Fn(K) -> V
where
    K: Eq + Hash + Clone,
    V: Clone,
    F: Fn(K) -> V,
{
    let cache = RefCell::new(HashMap::<K, V>::new());
    move |key| {
        if let Some(v) = cache.borrow().get(&key) {
            return v.clone();
        }
        let val = f(key.clone());
        cache.borrow_mut().insert(key, val.clone());
        val
    }
}

/// Memoize a **recursive** function.
///
/// `f(recur, key)` — call `recur(k)` for subproblems so they hit the cache.
pub fn memo_rec<K, V, F>(f: F) -> impl Fn(K) -> V
where
    K: Eq + Hash + Clone,
    V: Clone,
    F: Fn(&dyn Fn(K) -> V, K) -> V,
{
    let inner = Rc::new(RecInner {
        cache: RefCell::new(HashMap::new()),
        f,
    });
    move |key| inner.get(key)
}

/// Private recursive memo engine (not part of public API).
struct RecInner<K, V, F> {
    cache: RefCell<HashMap<K, V>>,
    f: F,
}

impl<K, V, F> RecInner<K, V, F>
where
    K: Eq + Hash + Clone,
    V: Clone,
    F: Fn(&dyn Fn(K) -> V, K) -> V,
{
    fn get(&self, key: K) -> V {
        if let Some(v) = self.cache.borrow().get(&key) {
            return v.clone();
        }
        let val = (self.f)(&|k| self.get(k), key.clone());
        self.cache.borrow_mut().insert(key, val.clone());
        val
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn fib_memo_rec() {
        let fib = memo_rec(
            |fib, n: u64| {
                if n <= 1 { n } else { fib(n - 1) + fib(n - 2) }
            },
        );
        assert_eq!(fib(0), 0);
        assert_eq!(fib(1), 1);
        assert_eq!(fib(10), 55);
        assert_eq!(fib(40), 102_334_155);
    }

    #[test]
    fn factorial_memo_rec() {
        let fact = memo_rec(|f, n: u64| if n <= 1 { 1 } else { n * f(n - 1) });
        assert_eq!(fact(10), 3_628_800);
    }

    #[test]
    fn memo_caches() {
        let calls = Cell::new(0u32);
        let double = memo(|n: i32| {
            calls.set(calls.get() + 1);
            n * 2
        });
        assert_eq!(double(21), 42);
        assert_eq!(double(21), 42);
        assert_eq!(calls.get(), 1);
        assert_eq!(double(3), 6);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn recursive_hits_cache() {
        let calls = Cell::new(0u32);
        let fib = memo_rec(|fib, n: u64| {
            calls.set(calls.get() + 1);
            if n <= 1 { n } else { fib(n - 1) + fib(n - 2) }
        });
        let _ = fib(10);
        let after_first = calls.get();
        assert!(after_first <= 11, "calls={after_first}");
        let _ = fib(10);
        assert_eq!(calls.get(), after_first, "second call must not recompute");
    }

    #[test]
    fn complex_key() {
        #[derive(Clone, Eq, PartialEq, Hash)]
        struct Key(i32, i32);

        let add = memo_rec(|_, Key(a, b)| a + b);
        assert_eq!(add(Key(2, 3)), 5);
    }
}
