use gedcomgraph::model::PersonId;
use gedcomgraph::model::gedcom::Dialect;
use gedcomgraph::parse_gedcom;

#[test]
fn parser_reads_version_dialects() {
    let seven = parse_gedcom("0 HEAD\n1 GEDC\n2 VERS 7.0\n0 TRLR\n");
    assert_eq!(seven.dialect, Dialect::Seven);
    assert_eq!(seven.version, "7.0");
    let five = parse_gedcom("0 HEAD\n1 GEDC\n2 VERS 5.5.1\n0 TRLR\n");
    assert_eq!(five.dialect, Dialect::FiveFive);
    let unknown = parse_gedcom("0 HEAD\n1 GEDC\n2 VERS 9.1\n0 TRLR\n");
    assert_eq!(unknown.dialect, Dialect::Unknown);
}

#[test]
fn parser_keeps_level_one_name_pieces() {
    let ged = parse_gedcom(
        "0 @I1@ INDI\n1 NAME John /Smith/\n1 GIVN John\n1 SURN Smith\n1 NICK Jack\n\
         1 NPFX Dr\n1 NSFX Jr\n1 SPFX van\n0 TRLR\n",
    );
    let p = ged.person(0).expect("person");
    let tags: Vec<&str> = p.pieces.iter().map(|x| x.tag.as_str()).collect();
    assert_eq!(tags, vec!["GIVN", "SURN", "NICK", "NPFX", "NSFX", "SPFX"]);
}

#[test]
fn parser_reads_name_pieces_under_name() {
    let ged = parse_gedcom(
        "0 @I1@ INDI\n1 NAME /Smith/\n2 GIVN John\n2 SURN Smith\n2 NICK Jack\n\
         2 NPFX Dr\n2 NSFX Jr\n2 SPFX van\n0 TRLR\n",
    );
    let p = ged.person(0).expect("person");
    assert_eq!(p.pieces.len(), 6);
}

#[test]
fn parser_ignores_void_and_dangling_pointers() {
    let ged = parse_gedcom(
        "0 @I1@ INDI\n1 FAMS @VOID@\n1 FAMS @F9@\n1 FAMC @VOID@\n\
         0 @F1@ FAM\n1 HUSB @VOID@\n1 WIFE @I9@\n1 CHIL @VOID@\n0 TRLR\n",
    );
    assert_eq!(ged.person_count(), 1);
    assert_eq!(ged.family_count(), 1);
    assert!(ged.person(0).expect("person").spouse_fams.is_empty());
    assert!(ged.person(0).expect("person").parent_fams.is_empty());
    assert!(ged.family(0).expect("family").husbands.is_empty());
    assert!(ged.family(0).expect("family").wives.is_empty());
    assert!(ged.family(0).expect("family").children.is_empty());
}

#[test]
fn parser_handles_family_privacy_and_generic_facts() {
    let ged = parse_gedcom(
        "0 @I1@ INDI\n1 SEX F\n1 FAMS @F1@\n\
         0 @F1@ FAM\n1 WIFE @I1@\n1 OCCU Weaver\n2 DATE 1900\n2 PLAC York\n\
         1 RESN privacy\n0 TRLR\n",
    );
    let f = ged.family(0).expect("family");
    assert!(f.restricted);
    assert!(
        f.facts
            .iter()
            .any(|x| x.tag == "OCCU" && x.date.as_deref() == Some("1900"))
    );
    assert_eq!(f.wives, vec![PersonId(0)]);
}

#[test]
fn parser_dedups_existing_family_links() {
    let ged = parse_gedcom(
        "0 @I1@ INDI\n1 SEX M\n1 FAMS @F1@\n\
         0 @F1@ FAM\n1 HUSB @I1@\n1 HUSB @I1@\n1 WIFE @I1@\n1 WIFE @I1@\n0 TRLR\n",
    );
    let f = ged.family(0).expect("family");
    assert_eq!(f.husbands.len(), 1);
    assert_eq!(f.wives.len(), 1);
}

#[test]
fn parser_skips_records_without_xref() {
    let ged = parse_gedcom("0 INDI\n1 NAME Nobody\n0 FAM\n1 MARR\n0 TRLR\n");
    assert_eq!(ged.person_count(), 0);
    assert_eq!(ged.family_count(), 0);
}

#[test]
fn parser_resolves_spouse_sides_from_sex() {
    let ged = parse_gedcom(
        "0 @I1@ INDI\n1 SEX M\n1 FAMS @F1@\n\
         0 @I2@ INDI\n1 SEX F\n1 FAMS @F1@\n\
         0 @F1@ FAM\n0 TRLR\n",
    );
    let f = ged.family(0).expect("family");
    assert_eq!(f.husbands, vec![PersonId(0)]);
    assert_eq!(f.wives, vec![PersonId(1)]);
}
