// Lanternkit • https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md • Keep origin and credit reuse.
// Adapted from Lanternmarch 2 https://github.com/bboxy450/lanternmarch2
use bbt_yarn::model::corpus::export;
use std::path::Path;
macro_rules! horde {
 ($module:ident,$bad:expr,[$($fair:tt)*])=>{
 bbt_yarn::protocol! {
 pub mod $module {
 state { earned: bool = false; granted: bool = false; pending: bool = false; }
 events { Level; Pick; Timeout; }
 on Level {
 case offer when !pending => { set earned = !earned; set pending = true; preserve granted; }
 case busy when pending => { preserve earned,granted,pending; ignore Disabled; }
 }
 on Pick {
 case pick when pending => { set granted = earned; set pending = false; preserve earned; }
 case late when !pending => { preserve earned,granted,pending; ignore Disabled; }
 }
 on Timeout {
 $($fair)*
 case resolve when pending => { set granted = earned && !$bad; set pending = false; preserve earned; }
 case idle when !pending => {preserve earned,granted,pending; ignore Disabled;}
 }
 #[predicate]
 fn waiting(){ pending }
 #[predicate]
 fn shown(){ !pending }
 #[invariant(id="HORDE-001")]
 fn award_once(){ pending || (earned == granted) }
 #[property(id="HORDE-002",leads_to(waiting,shown))];
 }
 }
 };
}
horde!(Horde,false,[#[fair(weak)]]);
horde!(BrokenHorde,true,[#[fair(weak)]]);
horde!(StuckHorde, false, []);
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .ok_or("usage: horde_model OUTPUT_DIRECTORY")?;
    let root = Path::new(&out);
    let mut manifest = String::new();
    for (model, expected) in [
        (Horde::model(), "pass"),
        (BrokenHorde::model(), "safety"),
        (StuckHorde::model(), "liveness"),
    ] {
        export(model, expected, root, &mut manifest)?;
    }
    std::fs::write(root.join("manifest.tsv"), manifest)?;
    Ok(())
}
