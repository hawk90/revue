//! CSS benchmarks
//!
//! Benchmarks for CSS parsing and style resolution.

use criterion::{criterion_group, criterion_main, Criterion};
use revue::style::{parse_css, Color};

/// Benchmark CSS parsing
fn bench_css_parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("css_parse");

    let simple_css = r#"
        .button {
            color: #ffffff;
            background: #333333;
        }
    "#;

    group.bench_function("simple", |b| {
        b.iter(|| {
            std::hint::black_box(parse_css(simple_css).unwrap());
        });
    });

    let medium_css = r#"
        :root {
            --primary: #3b82f6;
            --secondary: #6b7280;
            --success: #22c55e;
            --danger: #ef4444;
        }

        .container {
            display: flex;
            flex-direction: column;
            padding: 8px;
            gap: 4px;
        }

        .button {
            color: var(--primary);
            padding: 4px 8px;
            border: 1px solid var(--primary);
        }

        .button:hover {
            background: var(--primary);
            color: white;
        }

        .input {
            border: 1px solid var(--secondary);
            padding: 4px;
        }

        .input:focus {
            border-color: var(--primary);
        }
    "#;

    group.bench_function("medium", |b| {
        b.iter(|| {
            std::hint::black_box(parse_css(medium_css).unwrap());
        });
    });

    let large_css = generate_large_css(100);

    group.bench_function("large_100_rules", |b| {
        b.iter(|| {
            std::hint::black_box(parse_css(&large_css).unwrap());
        });
    });

    group.finish();
}

/// Generate large CSS for benchmarking
fn generate_large_css(rule_count: usize) -> String {
    let mut css = String::new();
    for i in 0..rule_count {
        css.push_str(&format!(
            r#"
            .widget-{} {{
                color: #{:02x}{:02x}{:02x};
                background: #{:02x}{:02x}{:02x};
                padding: {}px;
                margin: {}px;
            }}
            "#,
            i,
            (i * 3) % 256,
            (i * 5) % 256,
            (i * 7) % 256,
            (i * 11) % 256,
            (i * 13) % 256,
            (i * 17) % 256,
            i % 20,
            i % 10,
        ));
    }
    css
}

fn bench_style_apply(c: &mut Criterion) {
    let mut group = c.benchmark_group("style_apply");

    let css = r#"
        .button {
            color: #ffffff;
            background: #333333;
            padding: 4px 8px;
            border: 1px solid #666666;
        }
    "#;

    let sheet = parse_css(css).unwrap();
    let base_style = revue::style::Style::default();

    group.bench_function("single_rule", |b| {
        b.iter(|| {
            std::hint::black_box(sheet.apply(".button", &base_style));
        });
    });

    group.finish();
}

fn bench_color_ops(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_ops");

    group.bench_function("rgb", |b| {
        b.iter(|| {
            std::hint::black_box(Color::rgb(255, 128, 64));
        });
    });

    group.bench_function("hex_u32", |b| {
        b.iter(|| {
            std::hint::black_box(Color::hex(0xFFFFFF));
        });
    });

    group.bench_function("rgba", |b| {
        b.iter(|| {
            std::hint::black_box(Color::rgba(255, 128, 64, 200));
        });
    });

    group.finish();
}

/// Benchmark `StyleSheet::apply` on a small sheet: the lookup is by exact selector text
fn bench_selector_match(c: &mut Criterion) {
    let mut group = c.benchmark_group("selector_match");

    let css = r#"
        button { color: red; }
        .primary { color: blue; }
        #submit { color: green; }
        button.primary { color: purple; }
        button.primary:hover { color: orange; }
    "#;

    let sheet = parse_css(css).unwrap();

    group.bench_function("simple_element", |b| {
        let base = revue::style::Style::default();
        b.iter(|| {
            std::hint::black_box(sheet.apply("button", &base));
        });
    });

    group.bench_function("class", |b| {
        let base = revue::style::Style::default();
        b.iter(|| {
            std::hint::black_box(sheet.apply(".primary", &base));
        });
    });

    group.bench_function("id", |b| {
        let base = revue::style::Style::default();
        b.iter(|| {
            std::hint::black_box(sheet.apply("#submit", &base));
        });
    });

    group.finish();
}

/// Benchmark `StyleSheet::apply` in a large sheet. It compares the selector text
/// of every rule, so the cost grows with the rule count; the cascade's selector
/// index (PR #345) is not on this path.
fn bench_selector_indexing(c: &mut Criterion) {
    let mut group = c.benchmark_group("selector_indexing");

    let css = generate_large_css(100);

    let sheet = parse_css(&css).unwrap();
    let base = revue::style::Style::default();

    // One rule matches
    group.bench_function("match_class_in_100_rules", |b| {
        b.iter(|| {
            std::hint::black_box(sheet.apply(".widget-50", &base));
        });
    });

    // No rule matches
    group.bench_function("match_element_in_100_rules", |b| {
        b.iter(|| {
            std::hint::black_box(sheet.apply("button", &base));
        });
    });

    // The same lookup at growing rule counts
    for rule_count in [10, 50, 100, 500].iter() {
        let css = generate_large_css(*rule_count);
        let sheet = parse_css(&css).unwrap();

        group.bench_with_input(
            criterion::BenchmarkId::new("match_specific", rule_count),
            rule_count,
            |b, &_count| {
                b.iter(|| {
                    std::hint::black_box(sheet.apply(".widget-0", &base));
                });
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_css_parse,
    bench_style_apply,
    bench_color_ops,
    bench_selector_match,
    bench_selector_indexing,
);

criterion_main!(benches);
