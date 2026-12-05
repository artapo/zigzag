// Temporary (not committed): cuts and jumps of designs with a join or a set start/end,
// to compare upstream/main with the PR branch.
// cargo test --profile trial --test zz_join_repro -- --ignored --nocapture
use std::fmt::Write as _;

const CASES: &[(&str, &str)] = &[
    ("run_5mm", r#"<rect id="a_fill_join=run" x="0" y="0" width="20" height="30"/><rect id="b_fill" x="25" y="0" width="20" height="30"/>"#),
    ("jump_5mm", r#"<rect id="a_fill_join=jump" x="0" y="0" width="20" height="30"/><rect id="b_fill" x="25" y="0" width="20" height="30"/>"#),
    ("run_5mm_a0", r#"<rect id="a_fill_join=run_a=0" x="0" y="0" width="20" height="30"/><rect id="b_fill_a=0" x="25" y="0" width="20" height="30"/>"#),
    ("run_5mm_a90", r#"<rect id="a_fill_join=run_a=90" x="0" y="0" width="20" height="30"/><rect id="b_fill_a=90" x="25" y="0" width="20" height="30"/>"#),
    ("run_circles", r#"<circle id="a_fill_join=run" cx="12" cy="12" r="12"/><circle id="b_fill" cx="41" cy="12" r="12"/>"#),
    ("run_below", r#"<rect id="a_fill_join=run" x="0" y="0" width="30" height="15"/><rect id="b_fill" x="0" y="20" width="30" height="15"/>"#),
    ("run_chain", r#"<rect id="a_fill_join=run" x="0" y="0" width="15" height="25"/><rect id="b_fill_join=run" x="20" y="0" width="15" height="25"/><rect id="c_fill" x="40" y="0" width="15" height="25"/>"#),
    ("run_islands", r#"<path id="a_fill_join=run" d="M0,0h15v12h-15z M0,18h15v12h-15z"/><rect id="b_fill" x="20" y="0" width="20" height="30"/>"#),
    ("run_satin_next", r#"<rect id="a_fill_join=run" x="0" y="0" width="20" height="30"/><path id="b_satin" d="M25,0 L25,30" stroke="black" stroke-width="3" fill="none"/>"#),
    ("end_only", r#"<rect id="a_fill_en=0.3" x="0" y="0" width="20" height="30"/><rect id="b_fill" x="25" y="0" width="20" height="30"/>"#),
    ("start_end", r#"<rect id="a_fill_st=0.6_en=0.1" x="0" y="0" width="20" height="30"/><rect id="b_fill" x="25" y="0" width="20" height="30"/>"#),
    ("end_join", r#"<rect id="a_fill_join=run_en=0.3" x="0" y="0" width="20" height="30"/><rect id="b_fill" x="25" y="0" width="20" height="30"/>"#),
    ("start_next", r#"<rect id="a_fill_join=run" x="0" y="0" width="20" height="30"/><rect id="b_fill_st=0.5" x="25" y="0" width="20" height="30"/>"#),
    ("islands_end", r#"<path id="a_fill_en=0.2" d="M0,0h15v12h-15z M0,18h15v12h-15z"/><rect id="b_fill" x="20" y="0" width="20" height="30"/>"#),
];

#[test]
#[ignore]
fn joins() {
    let dir = std::env::temp_dir().join("zz_join_repro");
    std::fs::create_dir_all(&dir).unwrap();
    let mut out = String::new();
    for (name, body) in CASES {
        let path = dir.join(format!("{name}.svg"));
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="80mm" height="60mm" viewBox="0 0 80 60"><g fill="black">{body}</g></svg>"#
        );
        std::fs::write(&path, svg).unwrap();
        let d = zigzag::design_from_svg(&path).unwrap();
        let runs: Vec<_> = d.blocks.iter().flat_map(|b| &b.runs).collect();
        let jumps = d.blocks.iter().flat_map(|b| b.runs.iter().skip(1)).filter(|r| !r.trim_before).count();
        let pts: usize = runs.iter().map(|r| r.pts.len()).sum();
        // The cuts: how far the thread goes at each (mm).
        let mut cuts = String::new();
        for b in &d.blocks {
            for w in b.runs.windows(2).filter(|w| w[1].trim_before) {
                let (p, q) = (w[0].pts.last().unwrap(), w[1].pts[0]);
                let _ = write!(cuts, " {:.1}", p.dist(q) / 10.0);
            }
        }
        let _ = writeln!(out, "CASE {name:16} trims {:2} jumps {:2} runs {:2} pts {pts:5} cuts[mm]:{cuts}", d.trim_count(), jumps, runs.len());
    }
    print!("{out}");
}
