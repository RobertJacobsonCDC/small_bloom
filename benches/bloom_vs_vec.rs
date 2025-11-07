use criterion::{criterion_group, criterion_main, Criterion};
use small_bloom::{SmallBloom, HashValue};
use std::hint::black_box;

fn make_test_data(n: usize) -> Vec<HashValue> {
  // Simple pseudo-random hashes (already well-distributed)
  (0..n).map(|i| i as HashValue * 0x9E3779B97F4A7C15).collect()
}

fn run_bench_for_size(c: &mut Criterion, n: usize) {
  let mut set = make_test_data(n);
  set.sort_unstable(); // For binary search consistency

  // Build the Bloom filter
  let mut bloom = SmallBloom::new(64);
  for &h in &set {
    bloom.insert(h);
  }

  // Half hits (from set) + half misses (far away values)
  let queries: Vec<_> = (0..(n / 2))
      .map(|i| set[i])
      .chain((1000..(1000 + n / 2)).map(|i| i as u64 * 0x9E3779B97F4A7C15))
      .collect();

  let bench_id = format!("n={n:02}");

  // Linear Vec::contains
  c.bench_function(&format!("{bench_id} vec_contains"), |b| {
    b.iter(|| {
      let mut count = 0;
      for &q in &queries {
        if set.contains(&black_box(q)) {
          count += 1;
        }
      }
      black_box(count)
    });
  });

  // Bloom + Vec::contains
  c.bench_function(&format!("{bench_id} bloom_then_vec"), |b| {
    b.iter(|| {
      let mut count = 0;
      for &q in &queries {
        if bloom.might_contain(black_box(q)) && set.contains(&q) {
          count += 1;
        }
      }
      black_box(count)
    });
  });

  // Binary search
  c.bench_function(&format!("{bench_id} binary_search"), |b| {
    b.iter(|| {
      let mut count = 0;
      for &q in &queries {
        if set.binary_search(&black_box(q)).is_ok() {
          count += 1;
        }
      }
      black_box(count)
    });
  });
}

fn bench_small_sets(c: &mut Criterion) {
  for &n in &[3, 5, 10, 15, 20] {
    run_bench_for_size(c, n);
  }
}

criterion_group!(benches, bench_small_sets);
criterion_main!(benches);
