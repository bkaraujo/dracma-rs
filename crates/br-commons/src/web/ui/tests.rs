use super::*;
use std::collections::HashSet;

#[test]
fn icon_names_follow_font_awesome() {
    assert_eq!(Solid::HOUSE.icon(), "house");
    assert_eq!(Solid::ARROW_RIGHT.icon(), "arrow-right");
    assert_eq!(Solid::_0.icon(), "0");
    assert_eq!(Brands::_500PX.icon(), "500px");
    assert_eq!(Solid::HOUSE.name(), "HOUSE");
    assert_eq!(Regular::BELL.style(), "regular");
}

#[test]
fn svg_is_sized_decorative_and_uses_the_current_color() {
    let svg = Solid::HOUSE.svg().render();
    assert!(
        svg.starts_with("<svg class=\"fa fa-solid fa-house\" viewBox=\"0 0 "),
        "{svg}"
    );
    assert!(svg.contains(" 512\" width=\"1.25em\" height=\"1em\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\""));
    assert!(svg.ends_with("\"></path></svg>"));
    assert!(Solid::HOUSE.width() > 0);
}

#[test]
fn every_style_is_complete_and_has_unique_names() {
    assert_eq!(Solid::ALL.len(), 2001);
    assert!(Regular::ALL.len() > 200 && Brands::ALL.len() > 500);
    for names in [
        Solid::ALL
            .iter()
            .map(|icon| icon.name())
            .collect::<Vec<_>>(),
        Regular::ALL.iter().map(|icon| icon.name()).collect(),
        Brands::ALL.iter().map(|icon| icon.name()).collect(),
    ] {
        assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len());
    }
    assert!(
        Solid::ALL
            .iter()
            .all(|icon| !icon.path().is_empty() && icon.width() > 0)
    );
    assert_eq!(font_awesome::HEIGHT, 512);
}
