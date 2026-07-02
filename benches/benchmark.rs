// C:\Users\Tae\.gemini\antigravity\scratch\subordinates\benches\benchmark.rs

use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use subordinates::{solve_iterative_dfs, solve_leaf_to_root};

fn generate_star(n: usize) -> Vec<u32> {
    let mut parent = vec![0; n + 1];
    for offset_idx in 2..=n {
        parent[offset_idx] = 1;
    }
    parent
}

fn generate_line(n: usize) -> Vec<u32> {
    let mut parent = vec![0; n + 1];
    for offset_idx in 2..=n {
        parent[offset_idx] = (offset_idx - 1) as u32;
    }
    parent
}

fn generate_random(n: usize) -> Vec<u32> {
    let mut parent = vec![0; n + 1];
    // Simple LCG algorithm to avoid external dependencies like rand crate.
    let mut state = 0xACE1_u64;
    for offset_idx in 2..=n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let limit = (offset_idx - 1) as u64;
        let parent_val = (state % limit) + 1;
        parent[offset_idx] = parent_val as u32;
    }
    parent
}

fn bench_subordinates(c: &mut Criterion) {
    let sizes = [100, 5000, 100000];
    let mut group = c.benchmark_group("Subordinates Algorithms");
    
    for &n in sizes.iter() {
        // --- STAR TOPOLOGY ---
        let star_parents = generate_star(n);
        group.bench_with_input(BenchmarkId::new("DFS_Star", n), &n, |b, _| {
            b.iter(|| solve_iterative_dfs(n, &star_parents));
        });
        group.bench_with_input(BenchmarkId::new("LeafToRoot_Star", n), &n, |b, _| {
            b.iter(|| solve_leaf_to_root(n, &star_parents));
        });

        // --- LINE TOPOLOGY (Deep Chain) ---
        let line_parents = generate_line(n);
        group.bench_with_input(BenchmarkId::new("DFS_Line", n), &n, |b, _| {
            b.iter(|| solve_iterative_dfs(n, &line_parents));
        });
        group.bench_with_input(BenchmarkId::new("LeafToRoot_Line", n), &n, |b, _| {
            b.iter(|| solve_leaf_to_root(n, &line_parents));
        });

        // --- RANDOM TREE TOPOLOGY ---
        let random_parents = generate_random(n);
        group.bench_with_input(BenchmarkId::new("DFS_Random", n), &n, |b, _| {
            b.iter(|| solve_iterative_dfs(n, &random_parents));
        });
        group.bench_with_input(BenchmarkId::new("LeafToRoot_Random", n), &n, |b, _| {
            b.iter(|| solve_leaf_to_root(n, &random_parents));
        });
    }
    group.finish();
}

criterion_group!(benches, bench_subordinates);
criterion_main!(benches);
