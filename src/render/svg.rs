use crate::config::Gender;
use crate::engine::graph::Graph;
use crate::lines::segments::LineKind;
use crate::render::font_draw::Fonts;
use crate::render::svg_fmt::{push_fx1, push_hex};
use crate::render::theme::{
    COLOR_BACK_LINES, COLOR_BG, COLOR_DUP_DEFAULT, COLOR_FEMALE, COLOR_HEARTH, COLOR_LINES,
    COLOR_MALE, Scale,
};

pub fn render_svg(
    graph: &Graph,
    fonts: &Fonts,
    sc: &Scale,
    ox: f32,
    oy: f32,
    w: i32,
    h: i32,
) -> String {
    let a = &graph.anim;
    let cap = 256 + a.person_count() * 320 + (a.lines.len() + a.back_lines.len()) * 120;
    let mut s = String::with_capacity(cap);
    let _ = std::fmt::Write::write_fmt(
        &mut s,
        format_args!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n<rect width=\"{w}\" height=\"{h}\" fill=\""
        ),
    );
    push_hex(&mut s, COLOR_BG);
    s.push_str("\"/>\n");
    let family = crate::render::embed::face_name(fonts).unwrap_or("sans-serif");
    if let Some(style) = crate::render::embed::font_face_style(fonts) {
        s.push_str(&style);
    }
    s.push_str("<g>\n");

    for l in &a.lines {
        let (x1, y1, x2, y2) = (
            sc.sf(l.x1) + ox,
            sc.sf(l.y1) + oy,
            sc.sf(l.x2) + ox,
            sc.sf(l.y2) + oy,
        );
        if matches!(l.kind, LineKind::Curve { .. }) {
            s.push_str("<path d=\"M");
            push_fx1(&mut s, x1);
            s.push(' ');
            push_fx1(&mut s, y1);
            s.push(' ');
            s.push('C');
            push_fx1(&mut s, x1);
            s.push(' ');
            push_fx1(&mut s, y2);
            s.push(' ');
            push_fx1(&mut s, x2);
            s.push(' ');
            push_fx1(&mut s, y1);
            s.push(' ');
            push_fx1(&mut s, x2);
            s.push(' ');
            push_fx1(&mut s, y2);
        } else {
            s.push_str("<path d=\"M");
            push_fx1(&mut s, x1);
            s.push(' ');
            push_fx1(&mut s, y1);
            s.push(' ');
            s.push('L');
            push_fx1(&mut s, x2);
            s.push(' ');
            push_fx1(&mut s, y2);
        }
        s.push_str("\" stroke=\"");
        push_hex(&mut s, COLOR_LINES);
        s.push_str("\" stroke-width=\"");
        push_fx1(&mut s, 2.0 * sc.s);
        s.push_str("\" fill=\"none\"/>\n");
    }

    for l in &a.back_lines {
        s.push_str("<path d=\"M");
        push_fx1(&mut s, sc.si(l.x1) as f32 + ox);
        s.push(' ');
        push_fx1(&mut s, sc.si(l.y1) as f32 + oy);
        s.push(' ');
        s.push('L');
        push_fx1(&mut s, sc.si(l.x2) as f32 + ox);
        s.push(' ');
        push_fx1(&mut s, sc.si(l.y2) as f32 + oy);
        s.push_str("\" stroke=\"");
        push_hex(&mut s, COLOR_BACK_LINES);
        s.push_str("\" stroke-width=\"");
        push_fx1(&mut s, 1.5 * sc.s);
        s.push_str("\" stroke-dasharray=\"");
        push_fx1(&mut s, 4.0 * sc.s);
        s.push(' ');
        push_fx1(&mut s, 4.0 * sc.s);
        s.push_str("\" fill=\"none\"/>\n");
    }

    for owner in &a.bond_owners {
        let Some(f) = a.families.get(*owner as usize) else {
            continue;
        };
        let Some(b) = &f.bond else { continue };
        let dated = b.marriage_date.is_some();
        let d = if dated || b.w >= 20.0 { 8.0 } else { 6.0 } * sc.s;
        s.push_str("<circle cx=\"");
        push_fx1(&mut s, sc.sf(b.x) + ox + sc.sf(b.w) / 2.0);
        s.push_str("\" cy=\"");
        push_fx1(&mut s, sc.sf(b.y) + oy + sc.sf(b.h) / 2.0);
        s.push_str("\" r=\"");
        push_fx1(&mut s, d / 2.0);
        s.push_str("\" fill=\"");
        push_hex(&mut s, COLOR_HEARTH);
        s.push_str("\"/>\n");
    }

    for dl in &a.duplicate_lines {
        let c = match dl.gender {
            Gender::Male => COLOR_MALE,
            Gender::Female => COLOR_FEMALE,
            _ => COLOR_DUP_DEFAULT,
        };
        s.push_str("<path d=\"M");
        push_fx1(&mut s, sc.sf(dl.x1) + ox);
        s.push(' ');
        push_fx1(&mut s, sc.sf(dl.y1) + oy);
        s.push(' ');
        s.push('Q');
        push_fx1(&mut s, sc.sf(dl.x3) + ox);
        s.push(' ');
        push_fx1(&mut s, sc.sf(dl.y3) + oy);
        s.push(' ');
        push_fx1(&mut s, sc.sf(dl.x2) + ox);
        s.push(' ');
        push_fx1(&mut s, sc.sf(dl.y2) + oy);
        s.push_str("\" stroke=\"");
        push_hex(&mut s, c);
        s.push_str("\" stroke-width=\"");
        push_fx1(&mut s, 2.0 * sc.s);
        s.push_str("\" stroke-linecap=\"round\" fill=\"none\"/>\n");
    }

    super::svg_cards::draw_cards(&mut s, graph, fonts, sc, ox, oy, family);
    s.push_str("</g>\n</svg>\n");
    s
}
