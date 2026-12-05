// Temporary (not committed to the PR): edits of a linked text against the plan with cut exits Off.
// ZIGZAG_FONT_DIR=<repo>/fonts cargo test --profile trial --test zz_hunt_edits -- --ignored --nocapture --test-threads 1
use zigzag::document::{Document, TextSpec};
use zigzag::params::Kind;
#[test]
#[ignore]
fn hunt() {
    for font in ["Oswald", "Georgia", "Arial", "Fredoka", "Times New Roman"] {
        for text in ["Happy Birthday", "to you, dear", "Hello world", "ab cd ef", "Many happy returns"] {
            for edit in 0..4 {
                let mut d = Document::empty();
                let spec = |t: &str, size: f64| TextSpec { text: t.into(), font: font.into(), size_mm: size, kind: Kind::Satin, ..TextSpec::default() };
                d.add_lettering(&spec("Before", 8.0), (0.0, -60.0)).unwrap();
                let i = d.add_lettering(&spec(text, 15.0), (0.0, 0.0)).unwrap();
                d.add_lettering(&spec("Next", 8.0), (0.0, 60.0)).unwrap();
                d.shapes[i].params.link = Some((3.0, zigzag::params::Join::Jump));
                let mut cache = zigzag::design::PlanCache::default();
                d.plan_cached(&mut cache);
                let mut s = d.lettering(i).unwrap();
                match edit {
                    0 => s.text.insert(0, 'X'),
                    1 => { s.text.remove(3); }
                    2 => s.text.insert(4, 'o'),
                    _ => { s.text.remove(1); }
                }
                d.set_lettering(i, &s).unwrap();
                let edited = d.plan_cached(&mut cache).trim_count();
                let off = zigzag::design::PlanOptions { cut_exits: zigzag::design::CutExits::Off, ..d.plan_options() };
                let off = zigzag::design::plan(&d.name, &d.shapes, &off).trim_count();
                let fresh = d.plan().trim_count();
                println!("HUNT {font:16} {text:20} edit {edit} edited {edited:3} off {off:3} fresh {fresh:3}{}", if edited > off { "  <-- WORSE THAN OFF" } else { "" });
            }
        }
    }
}
