// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
mod aim;
mod bay;
mod beacon;
mod bonds;
mod city;
#[cfg(test)]
mod endurance;
mod flight;
mod garden;
mod grove;
mod keep;
mod lodge;
mod mage;
mod magic;
mod meadow;
mod painted;
#[cfg(not(test))]
mod play;
mod rubble;
mod sim;
mod sparks;
mod wharf;

#[derive(Default)]
struct Cast(bool);
impl Cast {
    fn press(&mut self, held: bool) {
        self.0 |= held;
    }
    fn take(&mut self) -> bool {
        std::mem::take(&mut self.0)
    }
}
#[test]
fn tap_between_steps() {
    let mut s = Cast::default();
    for down in [true, true, false] {
        s.press(down)
    }
    assert!(s.take());
    assert!(!s.take());
    s.press(true);
    s = Cast::default();
    assert!(!s.take());
}
