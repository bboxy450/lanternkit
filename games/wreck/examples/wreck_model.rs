// Lanternkit • https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md • Keep origin and credit reuse.
// Adapted from Lanternmarch 2 https://github.com/bboxy450/lanternmarch2
use bbt_yarn::model::corpus::export;
use std::path::Path;
macro_rules! wreck {
 ($module:ident,$bad:expr,[$($fair:tt)*])=>{
 bbt_yarn::protocol! {
 pub mod $module {
 state { pressed: bool = false; handled: bool = false; pending: bool = false; }
 events { Smash; Cancel; Step; }
 on Smash {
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
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args()
        .nth(1)
        .ok_or("usage: wreck_model OUTPUT_DIRECTORY")?;
    let root = Path::new(&out);
    let mut manifest = String::new();
    for (model, expected) in [
        (Wreck::model(), "pass"),
        (BrokenWreck::model(), "safety"),
        (StuckWreck::model(), "liveness"),
    ] {
        export(model, expected, root, &mut manifest)?;
    }
    std::fs::write(root.join("manifest.tsv"), manifest)?;
    Ok(())
}
