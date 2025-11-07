# Very small set membership checks

We benchmark three different strategies for checking set membership: a linear scan, a binary search, and a simple
Bloom filter variant.

**TL;DR:** `Vec::contains` wins every time for sets of size <= 20.

![line graph of results](bloom_bench.svg)

What follows is an LLM generated explanation of the results.

## 1. Small constant factors dominate at n <= 20

At such small sizes, $O(n)$ and $O(\log n)$ don’t matter. What matters are constant factors, instruction counts, and 
memory access patterns.
- `Vec::contains` is just a tight linear scan over a contiguous array of ≤ 20 `u64`s.
- Each check is a single compare + branch, likely all in L1 cache or even in registers.
- With branch prediction and speculative execution, the CPU can pipeline these checks.

For 20 elements, that’s maybe 20 comparisons and 20 predictable branches — a few dozen nanoseconds total. You cannot beat that with more complex control flow.

## 2. The Bloom filter adds overhead without payoff

A Bloom filter is designed for large sets where checking membership is expensive — e.g., hash table lookups or disk access.
Here, your “real” lookup (`Vec::contains`) is already trivial, so any pre-check overhead is pure loss.

Specifically:
- Every Bloom check adds two bitmask operations, two shifts, and an `AND` — plus one or two derived hash computations 
(`rotate_left`, `XOR`).
- Then, if it might contain, you still do the `Vec::contains` anyway.

For small `n`, you rarely save a miss check — and the CPU spends more time doing the bit twiddling than it would have spent doing a few compares.

## 3. Branch prediction favors sequential linear access

Branch prediction works best when control flow is simple and repetitive:

```rust
for &x in vec {
    if x == q {
        return true;
    }
}
```

If half your queries are misses, the CPU quickly learns the pattern “always miss” and speculatively executes through the loop at full speed.
Modern branch predictors are absurdly good at this — the cost per element can drop below 1 ns in the steady state.

In contrast:
- A Bloom filter uses more varied instructions and less predictable branching.
- Binary search introduces non-linear memory access (jumping around the array), which breaks cache prefetching and 
  branch prediction.

## 4. Cache behavior: linear scan is perfect

All 20 elements of the vector fit comfortably in L1 cache (≈ 32 KB).
A linear scan reads memory sequentially, which allows:
- hardware prefetchers to load upcoming elements automatically,
- no cache misses,
- no misaligned or random jumps.

Binary search, by contrast, jumps across the array (`mid = low + high / 2`), which:
- creates unpredictable access patterns,
- prevents sequential prefetch,
- and can occasionally cost a few extra cycles per miss.

## 5. Function call and branching overhead in Bloom filter

Even though your Bloom filter’s methods are `#[inline]`, the extra logic (bitwise ops, conditional checks, two derived hashes) means:
- more instruction dependencies,
- fewer opportunities for vectorization or instruction fusion,
- pipeline stalls between the hash computations and bit tests.

So while Bloom filters shine when membership tests are hundreds of times cheaper than full lookups, here they’re dozens of times more expensive.

## 6. When the Bloom filter would win

If your dataset scaled up (say 10 000 elements) and the true set lookup cost per element rose proportionally (e.g., due to complex comparisons, or I/O), then:
- Bloom filters would start filtering out most misses in constant time,
- The payoff would exceed the overhead.

But below 20 elements, the CPU does better with brute-force iteration than any probabilistic or logarithmic trick.

---

# Summary

For tiny, in-memory sets, the CPU’s branch predictor, cache prefetcher, and speculative execution engine are your algorithm.

`Vec::contains` wins because the hardware is already optimizing the linear scan for you.

| **Strategy**      | **Asymptotic** | **Constant Factors**                  | **Cache & Branch Behavior**             | **Result for n < 20** |
| ----------------- | -------------- | ------------------------------------- | --------------------------------------- | --------------------- |
| **Vec::contains** | O(n)           | Very low                              | Perfectly sequential, fully predictable | ✅ Fastest             |
| **Binary search** | O(log n)       | Moderate                              | Non-sequential jumps break prefetch     | ⚠️ Slower              |
| **Bloom + Vec**   | O(1)+O(n)      | High (bit ops + branch + double hash) | More instructions, no payoff            | ❌ Slowest             |
