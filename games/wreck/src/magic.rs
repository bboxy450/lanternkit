// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md

// Adapted from Lanterndelve 2 src/data.rs and sim.rs, https://github.com/bboxy450/lanterndelve2
// Keep the credit https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Marks live on impact sites. Their reactions change force and support, never health.
use crate::sim::V;
pub const FIRE: u8 = 0;
pub const WATER: u8 = 1;
pub const OIL: u8 = 2;
pub const FROST: u8 = 3;
pub const STORM: u8 = 4;
pub const EARTH: u8 = 5;
pub const AIR: u8 = 6;
const ICE: u8 = 7;
pub const ELEMENTS: [(&str, u32); 7] = [
    ("FIRE", 0xff8134),
    ("WATER", 0x49adff),
    ("OIL", 0xffb739),
    ("FROST", 0x93faff),
    ("STORM", 0xd099ff),
    ("EARTH", 0xb9de58),
    ("AIR", 0xc6f5ff),
];
pub fn color(el: u8) -> u32 {
    ELEMENTS[el.min(AIR) as usize].1
}
pub fn distance(a: V, b: V) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2]).hypot(a[1] - b[1])
}
pub struct Mark {
    pub pos: V,
    pub el: u8,
    pub life: f32,
}
pub struct Effect {
    pub radius: f32,
    pub fracture: f32,
    pub force: f32,
    pub name: &'static str,
    pub arc: bool,
}
pub fn react(marks: &mut Vec<Mark>, pos: V, el: u8, r: f32, power: f32) -> Effect {
    let mut e = Effect {
        radius: r,
        fracture: power,
        force: power,
        name: ELEMENTS[el as usize].0,
        arc: false,
    };
    let mut leave = Some(el);
    let old = marks
        .iter()
        .rposition(|m| distance(pos, m.pos) < 2.6)
        .map(|i| marks.remove(i).el);
    match (el, old) {
        (_, Some(ICE)) => {
            e.name = "SHATTER";
            e.fracture *= 2.;
            e.force *= 2.;
            leave = None;
        }
        (FIRE | STORM, Some(OIL)) => {
            e.name = "EXPLOSION";
            e.radius *= 1.65;
            e.fracture *= 1.8;
            e.force *= 2.3;
            leave = None;
        }
        (STORM, Some(WATER)) => {
            e.name = "CONDUCT";
            e.arc = true;
            e.force *= 2.;
            leave = None;
        }
        (FROST, Some(WATER)) | (WATER, Some(FROST)) => {
            e.name = "FREEZE";
            e.fracture = 0.;
            e.force = 0.;
            leave = Some(ICE);
        }
        (FIRE, Some(WATER)) => {
            e.name = "STEAM";
            e.radius *= 1.5;
            e.force *= 1.6;
            e.fracture *= 0.55;
            leave = None;
        }
        (WATER, Some(FIRE)) => {
            e.name = "SCALD";
            e.fracture *= 1.5;
            leave = None;
        }
        (FROST, Some(FIRE)) | (FIRE, Some(FROST)) => {
            e.name = "QUENCH";
            e.fracture = 0.;
            leave = None;
        }
        (AIR, _) => {
            e.radius *= 2.;
            e.force *= 2.4;
            e.fracture *= 0.35;
            leave = None;
        }
        (EARTH, _) => {
            e.radius *= 0.85;
            e.fracture *= 2.2;
            leave = None;
        }
        (OIL, _) => {
            e.fracture = 0.;
            e.force = 0.;
        }
        (WATER | FROST, _) => {
            e.fracture *= 0.25;
        }
        _ => {}
    }
    if let Some(el) = leave {
        marks.push(Mark { pos, el, life: 6. });
    }
    e
}
pub fn hint(el: u8) -> &'static str {
    match el {
        FIRE => "2 WATER 1 FIRE STEAM",
        WATER => "1 FIRE 2 WATER SCALD",
        OIL => "3 OIL 1 FIRE EXPLOSION",
        FROST => "2 WATER 4 FROST FREEZE",
        STORM => "2 WATER 5 STORM CONDUCT",
        EARTH => "2 WATER 4 FROST 6 EARTH SHATTER",
        AIR => "2 WATER 4 FROST 7 AIR SHATTER",
        _ => "",
    }
}

#[test]
fn hints_match_reactions() {
    for el in 0..ELEMENTS.len() as u8 {
        let text = hint(el);
        assert!(text.len() <= 35);
        let (casts, result) = text.rsplit_once(' ').unwrap();
        let mut marks = vec![];
        let mut words = casts.split_whitespace();
        let mut selected = false;
        let mut outcome = "";
        while let Some(key) = words.next() {
            let spell = key.parse::<u8>().unwrap() - 1;
            assert_eq!(words.next().unwrap(), ELEMENTS[spell as usize].0);
            selected |= spell == el;
            outcome = react(&mut marks, [0.; 3], spell, 3., 1.).name;
        }
        assert!(selected, "{text}");
        assert_eq!(outcome, result, "{text}");
    }
}

#[test]
fn marks_are_local_and_consumed_once() {
    let mut marks = vec![];
    let mut hit = |x, el| react(&mut marks, [x, 0., 0.], el, 3., 1.).name;
    hit(0., OIL);
    hit(2.6, WATER);
    assert_eq!(hit(-2.5, FIRE), "EXPLOSION");
    assert_eq!(hit(-2.5, FIRE), "FIRE");
    assert_eq!(hit(2.6, STORM), "CONDUCT");
    assert_eq!(hit(2.6, STORM), "STORM");
}

#[test]
fn reactions() {
    for (first, next, name) in [
        (OIL, FIRE, "EXPLOSION"),
        (OIL, STORM, "EXPLOSION"),
        (WATER, STORM, "CONDUCT"),
        (WATER, FROST, "FREEZE"),
        (WATER, FIRE, "STEAM"),
        (FIRE, WATER, "SCALD"),
        (FROST, FIRE, "QUENCH"),
    ] {
        let mut marks = vec![];
        let mut hit = |el| react(&mut marks, [0.; 3], el, 3., 1.);
        hit(first);
        assert_eq!(hit(next).name, name);
        if name == "FREEZE" {
            assert_eq!(hit(EARTH).name, "SHATTER");
        }
    }
}
