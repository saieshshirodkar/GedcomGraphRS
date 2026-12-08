use crate::config::Gender;
use crate::model::gedcom::GedcomData;
use crate::render::font_draw::{Fonts, Style};
use crate::render::svg_fmt::{push_alpha, push_esc, push_fx0, push_fx1, push_hex};
use crate::render::theme::{COLOR_FEMALE, COLOR_MALE, COLOR_UNDEFINED};

pub(crate) fn border_of(ged: &GedcomData, person: u32) -> [u8; 4] {
    match Gender::of_person(ged, person) {
        Gender::Male => COLOR_MALE,
        Gender::Female => COLOR_FEMALE,
        _ => COLOR_UNDEFINED,
    }
}

pub(crate) fn trunc(fonts: &Fonts, mut s: String, max_w: f32, px: f32, style: Style) -> String {
    if fonts.measure(&s, px, style) > max_w {
        while fonts.measure(&(s.clone() + "..."), px, style) > max_w && s.len() > 3 {
            s.pop();
        }
        s.push_str("...");
    }
    s
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Ink {
    pub fill: [u8; 4],
    pub family: &'static str,
}

pub(crate) fn push_text_el(
    o: &mut String,
    x: f32,
    baseline: f32,
    px: f32,
    style: Style,
    ink: Ink,
    body: &str,
) {
    let fill = ink.fill;
    let family = ink.family;
    let weight = if style == Style::Bold {
        " font-weight=\"bold\""
    } else {
        ""
    };
    let slant = if style == Style::Italic {
        " font-style=\"italic\""
    } else {
        ""
    };
    o.reserve(96 + body.len());
    o.push_str("<text x=\"");
    push_fx1(o, x);
    o.push_str("\" y=\"");
    push_fx1(o, baseline);
    o.push_str("\" font-family=\"");
    o.push_str(family);
    o.push_str("\" font-size=\"");
    push_fx0(o, px);
    o.push('"');
    o.push_str(weight);
    o.push_str(slant);
    o.push_str(" fill=\"");
    push_hex(o, fill);
    o.push('"');
    push_alpha(o, fill);
    o.push_str(" text-anchor=\"middle\">");
    push_esc(o, body);
    o.push_str("</text>\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::gedcom::{Fact, GPerson, Name};
    use crate::render::theme::COLOR_TEXT;

    fn ged_two() -> GedcomData {
        let mut g = GedcomData::empty();
        for (id, name, sex) in [
            ("I1", "A", Some("M")),
            ("I2", "B", Some("F")),
            ("I3", "C", None),
        ] {
            let mut facts = Vec::new();
            if let Some(x) = sex {
                facts.push(Fact::of("SEX", Some(x), Option::None));
            }
            g.push_person(GPerson {
                id: id.to_string(),
                names: vec![Name::of(name)],
                facts,
                parent_fams: Vec::new(),
                spouse_fams: Vec::new(),
                ..GPerson::default()
            });
        }
        g.reindex();
        g
    }

    #[test]
    fn border_by_gender() {
        let g = ged_two();
        assert_eq!(border_of(&g, 0), COLOR_MALE);
        assert_eq!(border_of(&g, 1), COLOR_FEMALE);
        assert_eq!(border_of(&g, 2), COLOR_UNDEFINED);
        assert_eq!(border_of(&g, 99), COLOR_UNDEFINED);
    }

    #[test]
    fn trunc_keeps_fitting_text() {
        let fonts = Fonts::empty();
        assert_eq!(
            trunc(&fonts, "Hi".to_string(), 1000.0, 68.0, Style::Bold),
            "Hi"
        );
    }

    #[test]
    fn text_el_shape() {
        let mut el = String::new();
        push_text_el(
            &mut el,
            10.0,
            20.0,
            68.0,
            Style::Bold,
            Ink {
                fill: COLOR_TEXT,
                family: "gedcomgraph",
            },
            "Hi",
        );
        assert!(el.contains("font-weight=\"bold\""));
        assert!(el.contains("text-anchor=\"middle\""));
        assert!(el.contains(">Hi</text>"));
        assert!(el.contains("font-family=\"gedcomgraph\""));
        let mut plain = String::new();
        push_text_el(
            &mut plain,
            0.0,
            0.0,
            56.0,
            Style::Regular,
            Ink {
                fill: COLOR_TEXT,
                family: "sans-serif",
            },
            "Yo",
        );
        assert!(!plain.contains("font-weight"));
        let mut esc = String::new();
        push_text_el(
            &mut esc,
            0.0,
            0.0,
            56.0,
            Style::Italic,
            Ink {
                fill: COLOR_TEXT,
                family: "sans-serif",
            },
            "a&b<c>d",
        );
        assert!(esc.contains(">a&amp;b&lt;c&gt;d</text>"));
        assert!(esc.contains("font-style=\"italic\""));
    }
}
