use gedcomgraph::render::font_draw::Fonts;
use gedcomgraph::render::font_file::Font;
use gedcomgraph::render::measure::measure_all;
use gedcomgraph::render::svg::render_svg;
use gedcomgraph::render::theme::Scale;
use gedcomgraph::{GedcomData, Graph, parse_gedcom};

struct Rand(u64);

impl Rand {
    fn new(seed: u64) -> Rand {
        Rand(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

fn full_run(graph: &mut Graph, fulcrum: u32, fonts: &Fonts, scale: &Scale) {
    graph.start_from(fulcrum);
    measure_all(graph, fonts, scale);
    graph.init_nodes();
    graph.place_nodes();
    assert!(graph.width().is_finite());
    assert!(graph.height().is_finite());
    for n in graph.anim.nodes.clone() {
        assert!(graph.node_x(n).is_finite(), "{n:?} x");
        assert!(graph.node_y(n).is_finite(), "{n:?} y");
    }
}

const LEVELS: &[&str] = &["0", "1", "2", "3", "2147483647", "-1", "x"];
const TAGS: &[&str] = &[
    "HEAD", "INDI", "FAM", "NAME", "SEX", "BIRT", "DATE", "FAMS", "FAMC", "HUSB", "WIFE", "CHIL",
    "CONT", "CONC", "RESN", "MARR", "GEDC", "VERS", "TRLR", "OCCU", "😀",
];
const VALUES: &[&str] = &[
    "",
    "@I1@",
    "@F1@",
    "@VOID@",
    "John /Smith/",
    "M",
    "1900",
    "BET 1900 AND 1950",
    "<&>",
    "é",
    "1 JAN 2000",
];

#[test]
fn random_gedcom_text_drives_full_pipeline_without_panic() {
    let fonts = Fonts::empty();
    let scale = Scale::of(4.0);
    for seed in 1..250u64 {
        let mut r = Rand::new(seed);
        let mut text = String::new();
        for _ in 0..r.below(40) {
            let level = LEVELS[r.below(LEVELS.len())];
            let tag = TAGS[r.below(TAGS.len())];
            let value = VALUES[r.below(VALUES.len())];
            if r.below(3) == 0 {
                text.push_str(&format!("{level} @I{}@ {tag} {value}\n", r.below(8)));
            } else {
                text.push_str(&format!("{level} {tag} {value}\n"));
            }
        }
        let ged = parse_gedcom(&text);
        let mut graph = Graph::with_gedcom(ged);
        full_run(&mut graph, 0, &fonts, &scale);
    }
}

fn person(id: &str, sex: &str, name: &str) -> gedcomgraph::model::GPerson {
    use gedcomgraph::model::{Fact, GPerson, Name};
    GPerson {
        id: id.to_string(),
        names: vec![Name::of(name)],
        facts: vec![Fact::of("SEX", Some(sex), Option::None)],
        parent_fams: Vec::new(),
        spouse_fams: Vec::new(),
        ..GPerson::default()
    }
}

#[test]
fn random_family_trees_stay_finite_and_idempotent() {
    use gedcomgraph::model::{FamilyId, PersonId};
    let fonts = Fonts::empty();
    let scale = Scale::of(4.0);
    let names = ["Ann /A/", "Bob /B/", "Éva /E/", "Kid <X>", "😀 /U/"];
    for seed in 1..60u64 {
        let mut r = Rand::new(seed);
        let mut ged = GedcomData::empty();
        let count = 2 + r.below(10);
        for i in 0..count {
            let sex = if r.below(2) == 0 { "M" } else { "F" };
            ged.push_person(person(&format!("I{i}"), sex, names[r.below(names.len())]));
        }
        let families = 1 + r.below(4);
        for f in 0..families {
            let a = PersonId(r.below(count) as u32);
            let b = PersonId(r.below(count) as u32);
            let child = PersonId(r.below(count) as u32);
            ged.push_family(gedcomgraph::model::GFamily::default());
            let fid = FamilyId(f as u32);
            ged.link_spouses(fid, &[a], &[b]);
            ged.link_children(fid, &[child]);
        }
        ged.reindex();
        let fulcrum = r.below(count) as u32;
        let mut graph = Graph::with_gedcom(ged);
        full_run(&mut graph, fulcrum, &fonts, &scale);
        let a = render_svg(&graph, &fonts, &scale, 0.0, 0.0, 1000, 1000);
        graph.place_nodes();
        let b = render_svg(&graph, &fonts, &scale, 0.0, 0.0, 1000, 1000);
        assert_eq!(a, b, "seed {seed} must render identically");
        assert!(a.starts_with("<svg"));
    }
}

#[test]
fn arbitrary_font_bytes_never_panic() {
    for seed in 1..200u64 {
        let mut r = Rand::new(seed);
        let len = r.below(256);
        let bytes: Vec<u8> = (0..len).map(|_| (r.next() & 0xff) as u8).collect();
        if let Some(font) = Font::from_bytes(bytes) {
            for c in ['A', 'é', '中', '\u{1F600}'] {
                let g = font.glyph_id(c);
                let _ = font.advance(g);
                let _ = font.outline(g, 0);
            }
            for g in [0u16, 1, 36, 2000, 60000] {
                let _ = font.advance(g);
                let _ = font.outline(g, 2);
            }
        }
    }
}
