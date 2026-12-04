// Temporary bench (not committed): first-plan time of a four-line 15 mm satin text, per font.
// cargo test --profile trial --test zz_bench_plan -- --ignored --nocapture
use zigzag::document::{Document, TextSpec};
use zigzag::params::Kind;

const TEXT: &str = "Happy Birthday\nto you, dear\nfriend! Many\nhappy returns";

#[test]
#[ignore]
fn bench() {
    let fonts: Vec<String> = std::env::var("FONTS").map_or_else(
        |_| {
            [
                "Fredoka", "Righteous", "Arial", "Arial:bold", "Oswald", "Times New Roman",
                "Georgia", "Verdana", "Bebas Neue", "Graduate", "Staatliches",
            ]
            .map(String::from)
            .to_vec()
        },
        |s| s.split(',').map(String::from).collect(),
    );
    let runs: usize = std::env::var("RUNS").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    for f in &fonts {
        let (font, bold) = f.strip_suffix(":bold").map_or((f.as_str(), false), |b| (b, true));
        let mut times = Vec::new();
        let mut sig = String::new();
        for _ in 0..runs {
            let mut d = Document::empty();
            let text = std::env::var("TEXT").map_or(TEXT.to_string(), |t| t.replace("\n", "
")); let size: f64 = std::env::var("SIZE").ok().and_then(|s| s.parse().ok()).unwrap_or(15.0); let spec = TextSpec { text, font: font.into(), bold, size_mm: size, kind: Kind::Satin, ..TextSpec::default() };
            d.add_lettering(&spec, (0.0, 0.0)).unwrap();
            let t = std::time::Instant::now();
            let p = d.plan();
            times.push(t.elapsed().as_secs_f64() * 1000.0);
            let n: usize = p.blocks.iter().flat_map(|b| &b.runs).map(|r| r.pts.len()).sum();
            let h = p.blocks.iter().flat_map(|b| &b.runs).flat_map(|r| &r.pts).fold(0u64, |h, q| {
                h.wrapping_mul(31).wrapping_add((q.x * 100.0).round() as i64 as u64).wrapping_mul(31).wrapping_add((q.y * 100.0).round() as i64 as u64)
            });
            sig = format!("{n} pts, {} trims, hash {h:016x}", p.trim_count());
        }
        times.sort_by(f64::total_cmp);
        let ts: Vec<String> = times.iter().map(|t| format!("{t:.0}")).collect();
        println!("BENCH {f:18} median {:7.0} ms  [{}]  {sig}", times[times.len() / 2], ts.join(" "));
    }
}

#[test]
#[ignore]
fn letters() {
    let fonts = [
        "Bebas Neue", "Cookie", "Dancing Script", "Fredoka", "Graduate", "Oswald", "Righteous",
        "Sacramento", "Satisfy", "Staatliches", "Yellowtail", "Hershey Sans", "Hershey Script",
        "EMS Allure", "EMS Readability", "EMS Tech", "Relief SingleLine", "Arial", "Arial:bold",
        "Times New Roman", "Times New Roman:bold", "Georgia", "Verdana",
    ];
    let chars = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789&?";
    for f in fonts {
        let (font, bold) = f.strip_suffix(":bold").map_or((f, false), |b| (b, true));
        for size in [8.0, 15.0] {
            let t = std::time::Instant::now();
            let (mut h, mut n, mut fails) = (0u64, 0usize, 0usize);
            for c in chars.chars() {
                let mut d = Document::empty();
                let spec = TextSpec { text: c.to_string(), font: font.into(), bold, size_mm: size, kind: Kind::Satin, ..TextSpec::default() };
                if d.add_lettering(&spec, (0.0, 0.0)).is_err() {
                    fails += 1;
                    continue;
                }
                let p = d.plan();
                for q in p.blocks.iter().flat_map(|b| &b.runs).flat_map(|r| &r.pts) {
                    n += 1;
                    h = h.wrapping_mul(31).wrapping_add((q.x * 100.0).round() as i64 as u64).wrapping_mul(31).wrapping_add((q.y * 100.0).round() as i64 as u64);
                }
                h = h.wrapping_mul(1_000_003).wrapping_add(p.trim_count() as u64);
            }
            println!("LETTERS {f:20} {size:>4} mm {n:7} pts {fails} fails hash {h:016x}  {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
        }
    }
}
