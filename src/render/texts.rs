use crate::model::flags::person_restricted;
use crate::model::gedcom::GedcomData;

pub fn given_name(display: &str) -> String {
    let value = display.trim();
    let slash = value.find('/');
    let last = value.rfind('/');
    let given = match (slash, last) {
        (Some(0), Some(1)) if value.len() > 2 => value.get(2..).unwrap_or(value),
        (Some(0), Some(e)) if e > 1 => value.get(1..e).unwrap_or(value),
        (Some(s), _) if s > 0 => value.get(..s).unwrap_or(value),
        _ => value,
    };
    let t = given.trim().to_string();
    if t.is_empty() {
        "[No name]".to_string()
    } else {
        t
    }
}

fn piece<'a>(p: &'a crate::model::gedcom::GPerson, tag: &str) -> Option<&'a str> {
    p.pieces
        .iter()
        .find(|x| x.tag == tag)
        .map(|x| x.value.as_str())
}

fn name_from_pieces(p: &crate::model::gedcom::GPerson) -> Option<String> {
    let given = [piece(p, "NPFX"), piece(p, "GIVN")]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let surname = [piece(p, "SPFX"), piece(p, "SURN"), piece(p, "NSFX")]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::new();
    if !given.is_empty() {
        out.push_str(&given);
    }
    if !surname.is_empty() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push('/');
        out.push_str(&surname);
        out.push('/');
    }
    (!out.is_empty()).then_some(out)
}

pub fn name_lines(ged: &GedcomData, person: u32, duplicate: bool) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if person_restricted(ged, person) {
        lines.push("[Restricted]".to_string());
    } else if let Some(p) = ged.person(person) {
        if let Some(n) = p.names.first() {
            lines.push(given_name(&n.display));
        } else if let Some(fallback) = name_from_pieces(p) {
            lines.push(given_name(&fallback));
        } else {
            lines.push("[No name]".to_string());
        }
    } else {
        lines.push("[No name]".to_string());
    }
    if duplicate {
        if let Some(last) = lines.last_mut() {
            last.push_str(" (2)");
        } else {
            lines.push("(2)".to_string());
        }
    }
    if lines.is_empty() {
        lines.push("[No name]".to_string());
    }
    lines
}

pub fn titles_of(ged: &GedcomData, person: u32) -> String {
    if person_restricted(ged, person) {
        return String::new();
    }
    if let Some(p) = ged.person(person) {
        let mut out = String::new();
        for f in &p.facts {
            if f.tag == "TITL"
                && let Some(v) = &f.value
            {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(v);
            }
        }
        return out;
    }
    String::new()
}

fn first_date(ged: &GedcomData, person: u32, tags: &[&str]) -> Option<String> {
    ged.person(person).and_then(|p| {
        p.facts
            .iter()
            .find(|f| tags.contains(&f.tag.as_str()) && f.date.is_some())
            .and_then(|f| f.date.clone())
    })
}

pub fn date_lines(ged: &GedcomData, person: u32) -> Vec<String> {
    if person_restricted(ged, person) {
        return Vec::new();
    }
    let birth = first_date(ged, person, &["BIRT"]);
    let christening = if birth.is_none() {
        first_date(ged, person, &["CHR", "BAPM"])
    } else {
        Option::None
    };
    let death = first_date(ged, person, &["DEAT"]);
    let mut birth_line = String::new();
    if let Some(b) = birth {
        birth_line.push_str("\u{2605} ");
        birth_line.push_str(&b);
    } else if let Some(c) = christening {
        birth_line.push_str("\u{2248} ");
        birth_line.push_str(&c);
    }
    let mut death_line = String::new();
    if let Some(d) = death {
        death_line.push_str("\u{271B} ");
        death_line.push_str(&d);
    }
    let mut lines: Vec<String> = Vec::new();
    if !birth_line.is_empty() && !death_line.is_empty() {
        if birth_line.chars().count() > 7 || death_line.chars().count() > 7 {
            lines.push(birth_line);
            lines.push(death_line);
        } else {
            lines.push(birth_line + "  " + &death_line);
        }
    } else if !birth_line.is_empty() {
        lines.push(birth_line);
    } else if !death_line.is_empty() {
        lines.push(death_line);
    } else if let Some(p) = ged.person(person) {
        for f in &p.facts {
            if f.tag == "CHAN" {
                continue;
            }
            if let Some(d) = &f.date {
                lines.push(d.clone());
                break;
            }
        }
    }
    lines
}
