use crate::config::{Card, Match, Side};
use crate::core::NodeId;
use crate::engine::animator::Animator;
use crate::layout::union::Union;
use crate::lines::segments::{LineKind, LineSeg};
use crate::model::gedcom::{FamilyId, PersonId};
use crate::nodes::family::{BondData, FamilyNodeData};
use crate::nodes::person::PersonNodeData;
use crate::render::font_cmap::parse as parse_cmap;
use crate::render::svg::render_svg;
use crate::render::texts::{date_lines, given_name};
use crate::render::theme::Scale;

fn person(id: u32, x: f32, w: f32) -> PersonNodeData {
    let mut p = PersonNodeData::single(id, Card::Regular, 0);
    p.base.x = x;
    p.base.w = w;
    p.base.h = 20.0;
    p
}

#[test]
fn kin_accessors_handle_missing_and_incomplete_links() {
    let mut a = Animator::fresh();
    let mut p = person(7, 0.0, 40.0);
    p.family = Some(3);
    p.origin = Some(NodeId::Person(9));
    a.persons.push(p);
    a.persons.push(person(8, 0.0, 30.0));
    let mut f = FamilyNodeData::of(4, false, Side::None, false, 0);
    f.partners = vec![0, 1];
    f.bond = Some(BondData::empty());
    a.families.push(f);

    assert!(a.node_persons(NodeId::Person(99)).is_empty());
    assert_eq!(a.node_person_count(NodeId::Family(99)), 0);
    assert_eq!(a.node_husband(NodeId::Person(0)), None);
    assert_eq!(a.node_wife(NodeId::Person(0)), None);
    assert_eq!(a.node_partner(NodeId::Person(0), 0), None);
    assert_eq!(a.node_partner(NodeId::Person(1), 0), Some(1));
    assert_eq!(a.node_partner(NodeId::Person(1), 1), None);
    assert_eq!(
        a.node_partner_origin(NodeId::Person(0), 0),
        Some(NodeId::Person(9))
    );

    a.families[0].partners = vec![];
    assert_eq!(a.node_husband(NodeId::Family(0)), None);
    assert_eq!(a.node_wife(NodeId::Family(0)), None);
    assert_eq!(a.node_partner(NodeId::Family(0), 0), None);
}

#[test]
fn slide_handles_both_directions_and_gaps() {
    let mut a = Animator::fresh();
    a.persons.push(person(0, 0.0, 40.0));
    a.persons.push(person(1, 45.0, 40.0));
    a.persons.push(person(2, 100.0, 40.0));
    a.set_node_next(NodeId::Person(0), Some(NodeId::Person(1)));
    a.set_node_prev(NodeId::Person(1), Some(NodeId::Person(0)));
    a.set_node_next(NodeId::Person(1), Some(NodeId::Person(2)));
    a.set_node_prev(NodeId::Person(2), Some(NodeId::Person(1)));
    a.set_node_union(NodeId::Person(0), Some(1));
    a.set_node_union(NodeId::Person(1), Some(1));
    a.set_node_union(NodeId::Person(2), Some(2));

    a.slide_node(NodeId::Person(0), 20.0);
    assert!(a.node_x(NodeId::Person(1)) > 45.0);
    a.slide_node(NodeId::Person(2), -20.0);
    assert!(a.node_x(NodeId::Person(1)) < 100.0);

    let mut a2 = Animator::fresh();
    a2.persons.push(person(0, 0.0, 40.0));
    a2.persons.push(person(1, 45.0, 40.0));
    a2.set_node_next(NodeId::Person(0), Some(NodeId::Person(1)));
    a2.set_node_union(NodeId::Person(0), Some(1));
    a2.set_node_union(NodeId::Person(1), Some(2));
    a2.slide_node(NodeId::Person(0), 20.0);
    assert!(a2.node_x(NodeId::Person(1)) > 45.0);
}

#[test]
fn acquired_origin_placement_handles_missing_nodes() {
    let mut a = Animator::fresh();
    let mut acquired = person(1, 0.0, 40.0);
    acquired.acquired = true;
    acquired.origin = Some(NodeId::Person(0));
    a.persons.push(person(0, 50.0, 40.0));
    a.persons.push(acquired);
    let mut f = FamilyNodeData::of(3, false, Side::Left, true, 0);
    f.partners = vec![1, 99];
    a.families.push(f);
    a.place_acquired_origin_x(NodeId::Family(0));
    a.place_acquired_origin_y(NodeId::Family(0));
    assert!(a.node_x(NodeId::Person(0)).is_finite());
}

#[test]
fn union_helpers_cover_person_and_family_origins() {
    let mut a = Animator::fresh();
    let mut p = person(0, 0.0, 40.0);
    p.origin = Some(NodeId::Person(2));
    a.persons.push(p);
    let mut p1 = person(1, 60.0, 40.0);
    p1.origin = Some(NodeId::Person(2));
    a.persons.push(p1);
    a.persons.push(person(2, 0.0, 20.0));
    let mut f = FamilyNodeData::of(4, false, Side::None, true, 0);
    f.partners = vec![0, 1];
    a.families.push(f);

    let mut u = Union::of(0);
    assert!(u.is_empty());
    assert_eq!(u.len(), 0);
    u.ancestor = Some(NodeId::Family(0));
    u.list = vec![NodeId::Person(0), NodeId::Person(1)];
    a.unions.push(u);
    assert_eq!(a.union_origins(0).len(), 2);
    let mut single = Union::of(0);
    single.ancestor = Some(NodeId::Person(0));
    a.unions.push(single);
    assert_eq!(a.union_origins(1), vec![NodeId::Person(2)]);
    assert_eq!(a.union_center_rel_x(1), 20.0);
    assert_eq!(a.union_refresh_width(0), 100.0);
    assert_eq!(a.union_refresh_height(0), 20.0);
    a.union_set_x(0, 10.0);
    assert_eq!(a.node_x(NodeId::Person(0)), 10.0);
}

#[test]
fn back_line_geometry_covers_all_shapes() {
    let mut a = Animator::fresh();
    let mut p0 = person(0, 0.0, 40.0);
    p0.base.y = 10.0;
    let mut p1 = person(1, 100.0, 40.0);
    p1.base.y = 10.0;
    a.persons.push(p0);
    a.persons.push(p1);
    let mut bond0 = BondData::empty();
    bond0.x = 50.0;
    bond0.y = 20.0;
    bond0.w = 39.0;
    bond0.h = 20.0;
    bond0.overlap = 7.0;
    let mut f0 = FamilyNodeData::of(0, false, Side::Left, true, 0);
    f0.partners = vec![0];
    f0.bond = Some(bond0);
    f0.base.next = Some(NodeId::Family(1));
    let mut bond1 = BondData::empty();
    bond1.x = 200.0;
    bond1.y = 20.0;
    bond1.w = 23.0;
    bond1.h = 20.0;
    let mut f1 = FamilyNodeData::of(1, false, Side::Right, true, 0);
    f1.partners = vec![1];
    f1.bond = Some(bond1);
    f1.base.prev = Some(NodeId::Family(0));
    a.families.push(f0);
    a.families.push(f1);

    for ltr in [true, false] {
        for side in [Side::Left, Side::Right] {
            for stamp in [Match::Near, Match::Middle, Match::Far] {
                let mut line = LineSeg::of(LineKind::Back {
                    owner: 0,
                    node: 0,
                    side,
                    stamp,
                    no_partners: false,
                    ltr,
                });
                line.update(&a.persons, &a.families);
                assert!(line.x1.is_finite() && line.x2.is_finite());
            }
        }
    }
    for ltr in [true, false] {
        for side in [Side::Left, Side::Right] {
            let mut line = LineSeg::of(LineKind::Back {
                owner: 0,
                node: 0,
                side,
                stamp: Match::Middle,
                no_partners: true,
                ltr,
            });
            line.update(&a.persons, &a.families);
            assert!(line.x2.is_finite());
        }
    }
    a.families[0].bond.as_mut().expect("bond").marriage_date = Some("1895".to_string());
    for ltr in [true, false] {
        for side in [Side::Left, Side::Right] {
            let mut line = LineSeg::of(LineKind::Back {
                owner: 0,
                node: 0,
                side,
                stamp: Match::Near,
                no_partners: false,
                ltr,
            });
            line.update(&a.persons, &a.families);
            assert!(line.x2.is_finite());
        }
    }
}

#[test]
fn setters_and_kin_fallbacks() {
    let mut a = Animator::fresh();
    a.persons.push(person(0, 0.0, 40.0));
    a.families
        .push(FamilyNodeData::of(1, false, Side::None, true, 0));
    for nid in [NodeId::Person(99), NodeId::Family(99), NodeId::Family(0)] {
        a.set_node_group(nid, Some(1));
        a.set_node_youth(nid, Some(1));
        a.set_node_union(nid, Some(1));
        a.set_node_prev(nid, Some(NodeId::Person(0)));
        a.set_node_next(nid, Some(NodeId::Person(0)));
        a.set_node_x(nid, 5.0);
        a.set_node_y(nid, 5.0);
        a.set_node_raw_x(nid, 5.0);
    }
    a.persons.push(person(2, 0.0, 40.0));
    assert_eq!(a.node_husband(NodeId::Person(2)), Some(2));
    assert_eq!(a.node_wife(NodeId::Person(2)), Some(2));
    assert_eq!(a.node_partner(NodeId::Person(1), 0), Some(1));
    assert_eq!(a.node_partner(NodeId::Person(1), 1), None);
    a.families[0].partners = vec![0];
    assert_eq!(a.node_wife(NodeId::Family(0)), Some(0));
    a.families[0].partners = vec![0, 1];
    assert_eq!(a.node_wife(NodeId::Family(0)), Some(1));
    assert_eq!(a.node_husband(NodeId::Family(0)), Some(0));
}

#[test]
fn ascend_helpers_cover_person_origins_and_empty_unions() {
    let mut a = Animator::fresh();
    let mut p = person(0, 0.0, 40.0);
    p.origin = Some(NodeId::Person(2));
    a.persons.push(p);
    a.persons.push(person(2, 0.0, 20.0));
    a.unions.push(Union::of(0));
    assert_eq!(
        a.family_or_single_origins(NodeId::Person(0)),
        vec![NodeId::Person(2)]
    );
    assert!(a.family_or_single_origins(NodeId::Person(2)).is_empty());
    a.union_initialize_descendants(0);
    a.union_initialize_youths(0);
    a.union_move_descending(99, 5.0);
    let mut u = Union::of(2);
    u.ancestor = Some(NodeId::Person(0));
    a.unions.push(u);
    a.union_move_ascending(1, -5.0);
    assert!(a.node_x(NodeId::Person(0)).is_finite());
}

#[test]
fn id_conversions_and_display() {
    let pid = PersonId::from(7u32);
    assert_eq!(u32::from(pid), 7);
    assert_eq!(usize::from(pid), 7);
    assert_eq!(format!("{pid}"), "7");
    let fid = FamilyId::from(3u32);
    assert_eq!(u32::from(fid), 3);
    assert_eq!(usize::from(fid), 3);
}

#[test]
fn text_edge_paths() {
    assert_eq!(given_name("//A"), "A");
    assert_eq!(given_name("/Smith/ Jr"), "Smith");
    assert_eq!(Scale::of(f32::NAN).s, 4.0);
    assert_eq!(crate::parser::date::estimate_year("BET 1900"), Some(1900));
}

#[test]
fn cmap_rejects_truncated_and_invalid_subtables() {
    assert!(parse_cmap(&[], 0).is_none());
    assert!(parse_cmap(&[0u8; 8], 0).is_none());
    assert!(parse_cmap(&[0u8; 64], 60).is_none());
    let mut bad = vec![0u8; 32];
    bad[0] = 0;
    bad[1] = 4;
    for v in bad.iter_mut().skip(4) {
        *v = 0xff;
    }
    let _ = parse_cmap(&bad, 0);
}

#[test]
fn svg_renders_titles_and_large_mini_counts() {
    use crate::engine::graph::Graph;
    use crate::model::gedcom::{Fact, GPerson, GedcomData, Name};
    use crate::render::font_draw::Fonts;

    let mut ged = GedcomData::empty();
    ged.push_person(GPerson {
        id: "I1".to_string(),
        names: vec![Name::of("Ann /A/")],
        facts: vec![Fact::of("TITL", Some("Countess"), None)],
        parent_fams: Vec::new(),
        spouse_fams: Vec::new(),
        ..GPerson::default()
    });
    ged.reindex();
    let mut graph = Graph::with_gedcom(ged);
    let mut actor = PersonNodeData::single(0, Card::Regular, 0);
    actor.base.x = 10.0;
    actor.base.y = 10.0;
    actor.base.w = 100.0;
    actor.base.h = 80.0;
    graph.anim.persons.push(actor);
    let mut mini = PersonNodeData::single(0, Card::Ancestry, -1);
    mini.base.x = 120.0;
    mini.base.y = 10.0;
    mini.base.w = 40.0;
    mini.base.h = 20.0;
    mini.base.mini = true;
    mini.amount = 120;
    graph.anim.persons.push(mini);
    graph.anim.nodes.push(NodeId::Person(0));
    graph.anim.nodes.push(NodeId::Person(1));
    let fonts = Fonts::empty();
    let svg = render_svg(&graph, &fonts, &Scale::of(1.0), 0.0, 0.0, 500, 200);
    assert!(svg.contains("100+"));
    assert!(svg.contains("Countess"));
}

#[test]
fn date_lines_handles_death_only() {
    use crate::model::gedcom::{Fact, GPerson, GedcomData, Name};
    let mut ged = GedcomData::empty();
    ged.push_person(GPerson {
        id: "I1".to_string(),
        names: vec![Name::of("Ann")],
        facts: vec![Fact::dated("DEAT", Some("1940"))],
        parent_fams: Vec::new(),
        spouse_fams: Vec::new(),
        ..GPerson::default()
    });
    ged.reindex();
    assert_eq!(date_lines(&ged, 0), vec!["✛ 1940".to_string()]);
    assert!(date_lines(&ged, 99).is_empty());
}
