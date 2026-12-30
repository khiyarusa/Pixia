//! Stage 43 criterion benches: Rust image optimizer (lossless WebP) + compile.
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn bench_optimizer(c: &mut Criterion) {
    let mut group = c.benchmark_group("export_optimizer");
    let pixels: Vec<u8> = (0..256 * 256 * 4)
        .map(|i| ((i * 37 + (i / 13) * 11) % 251) as u8)
        .collect();
    group.bench_function("webp_lossless_256", |b| {
        b.iter(|| pixia_export::encode_webp_lossless(256, 256, black_box(&pixels)).unwrap())
    });
    group.bench_function("icon_render_128", |b| {
        b.iter(|| pixia_export::render_icon_png(black_box("logo"), 128).unwrap())
    });
    group.bench_function("compile_starter", |b| {
        let project = pixia_commands::starter_project("Bench");
        b.iter(|| pixia_compiler::compile(black_box(&project)).unwrap())
    });
    group.finish();
}

criterion_group!(benches, bench_optimizer);
criterion_main!(benches);
