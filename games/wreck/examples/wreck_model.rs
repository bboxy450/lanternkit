// Lanternkit • https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md • Keep origin and credit reuse.
// Adapted from Lanternmarch 2 https://github.com/bboxy450/lanternmarch2
use bbt_yarn::model::corpus::export;
use std::path::Path;
macro_rules! wreck {
 ($module:ident,$bad:expr,[$($fair:tt)*])=>{
 bbt_yarn::protocol! {
 pub mod $module {
 state { pressed: bool = false; handled: bool = false; pending: bool = false; }
 events { Cast; Cancel; Step; }
 on Cast {
 case buffer when !pending => { set pressed = !pressed; set pending = true; preserve handled; }
 case busy when pending => { preserve pressed,handled,pending; ignore Disabled; }
 }
 on Cancel {
 case cancel when pending => { set handled = pressed; set pending = false; preserve pressed; }
 case late when !pending => { preserve pressed,handled,pending; ignore Disabled; }
 }
 on Step {
 $($fair)*
 case resolve when pending => { set handled = pressed && !$bad; set pending = false; preserve pressed; }
 case idle when !pending => {preserve pressed,handled,pending; ignore Disabled;}
 }
 #[predicate]
 fn waiting(){ pending }
 #[predicate]
 fn shown(){ !pending }
 #[invariant(id="WRECK-001")]
 fn consume_once(){ pending || (pressed == handled) }
 #[property(id="WRECK-002",leads_to(waiting,shown))];
 }
 }
 };
}
wreck!(Wreck,false,[#[fair(weak)]]);
wreck!(BrokenWreck,true,[#[fair(weak)]]);
wreck!(StuckWreck, false, []);
// Project one voxel across separation, repeat hits, a mend and another blast.
macro_rules! ownership {
    ($module:ident,$bad:expr) => {
        bbt_yarn::protocol! {
        pub mod $module {
        state { fixed: bool = true; loose: bool = false; resting: bool = false; }
        events { Detach; Mend; Settle; Wake; Split; }
 on Split {
 case fragment when loose => {set fixed = $bad; set resting = false; preserve loose;}
 case anchored when !loose => {preserve fixed,loose,resting; ignore Disabled;}
 }
        on Detach {
        case fracture when fixed => { set fixed = false; set loose = true; preserve resting; }
        case free when !fixed => {preserve fixed,loose,resting; ignore Disabled;}
        }
        on Mend {
        case repair when loose => {set fixed = true; set loose = $bad; set resting = false;}
        case intact when !loose => {preserve fixed,loose,resting; ignore Disabled;}
        }
        on Settle {
 case land when loose => { set resting = true; preserve fixed,loose; }
 case still when !loose => {preserve fixed,loose,resting; ignore Disabled;}
 }
 on Wake {
 case blast when resting => {set resting = false; preserve fixed,loose;}
 case awake when !resting => {preserve fixed,loose,resting; ignore Disabled;}
 }
 #[invariant(id="WRECK-003")]
        fn one_owner(){ (fixed != loose) && (!resting || loose) }
        }
        }
    };
}
ownership!(Brick, false);
ownership!(DuplicateBrick, true);
// Game::frame: active input wins even on a P edge. Expire spans five quiet seconds.
macro_rules! pilot {
    ($module:ident,$bad:expr) => {
        bbt_yarn::protocol! {
            pub mod $module {
                state { auto: bool = false; player: bool = false; expired: bool = false; }
                events { Input; ToggleP; Expire; }
                on Input {
                    case take_over when true => {
                        set auto = auto && $bad; set player = true; set expired = false;
                    }
                }
                on ToggleP {
                    case toggle when true => {
                        set auto = !auto; set player = false; set expired = false;
                    }
                }
                on Expire {
                    case resume when true => {
                        set auto = true; set player = false; set expired = true;
                    }
                }
                #[invariant(id="WRECK-004")]
                fn control_owner(){ (!player || !auto) && (!expired || auto) }
            }
        }
    };
}
pilot!(IdlePilot, false);
pilot!(StolenControls, true);

// An impact can promote a lot once. Repair keeps the individual brick owners.
macro_rules! lot {
    ($module:ident,$bad:expr) => {
        bbt_yarn::protocol! {
        pub mod $module {
        state { plan: bool = true; active: bool = false; }
        events { Hit; Mend; Reset; }
        on Hit { case activate when true => {set plan = $bad; set active = true;} }
        on Mend { case repair when true => {set plan = plan;set active = active;} }
        on Reset { case rebuild when true => {set plan = true;set active = false;} }
        #[invariant(id="WRECK-005")]
        fn single_lot_owner(){ (plan || active) && !(plan && active) }
        }
        }
    };
}
lot!(Lot, false);
lot!(DuplicateLot, true);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .ok_or("usage: wreck_model OUTPUT_DIRECTORY")?;
    let root = Path::new(&out);
    let mut manifest = String::new();
    for (model, expected) in [
        (Wreck::model(), "pass"),
        (Lot::model(), "pass"),
        (DuplicateLot::model(), "safety"),
        (Brick::model(), "pass"),
        (IdlePilot::model(), "pass"),
        (StolenControls::model(), "safety"),
        (DuplicateBrick::model(), "safety"),
        (BrokenWreck::model(), "safety"),
        (StuckWreck::model(), "liveness"),
    ] {
        export(model, expected, root, &mut manifest)?;
    }
    std::fs::write(root.join("manifest.tsv"), manifest)?;
    Ok(())
}
