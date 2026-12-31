// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
#[cfg(not(test))]
mod play;
pub mod sim;

#[derive(Default)]
struct Smash(bool);
impl Smash {
    fn press(&mut self, held: bool) {
        self.0 |= held;
    }
    fn take(&mut self) -> bool {
        std::mem::take(&mut self.0)
    }
}
#[test]
fn tap_between_steps() {
    let mut s = Smash::default();
    for down in [true, true, false] {
        s.press(down)
    }
    assert!(s.take());
    assert!(!s.take());
    s.press(true);
    s = Smash::default();
    assert!(!s.take());
}
