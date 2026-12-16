// Lanternkit — https://github.com/bboxy450/lanternkit
// Origin and credit policy: https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md. Reusing this? Keep this notice and credit it as
// "Copied from", "Adapted from" or "Inspired by" Lanternkit.

//! The promise, on a real Rust cartridge: change a rule, rebuild, and the running world goes on
//! under the new rule; change the world's shape and it starts over. Builds three copies of
//! games/horde with cargo, so it takes a minute the first time.

use bboxy450_wasm::{Cart, Input, Limits, Swap};
use std::path::{Path, PathBuf};

/// Copy games/horde to a scratch folder, apply `edit` to its source, build it, return the wasm.
fn build(name: &str, edit: impl Fn(String) -> String) -> Vec<u8> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    for file in ["Cargo.toml", "Cargo.lock", "src/art.rs", "src/view.rs"] {
        std::fs::copy(root.join("games/horde").join(file), dir.join(file)).unwrap();
    }
    let source = std::fs::read_to_string(root.join("games/horde/src/lib.rs")).unwrap();
    let edited = edit(source.clone());
    assert!(name == "a" || edited != source, "swap mutation must apply");
    std::fs::write(dir.join("src/lib.rs"), edited).unwrap();
    let ok = std::process::Command::new("cargo")
        .args([
            "build",
            "--locked",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--target-dir",
        ])
        .arg(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("carts"))
        .arg("--manifest-path")
        .arg(dir.join("Cargo.toml"))
        .status()
        .unwrap()
        .success();
    assert!(ok, "{name} builds");
    std::fs::read(
        PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("carts/wasm32-unknown-unknown/release/horde.wasm"),
    )
    .unwrap()
}

/// The world's clock and kill count, read straight from its bytes (`seed: u32, t: f32, x, z, life: f32, kills: u32`).
fn clock(c: &Cart) -> (f32, u32) {
    let s = c.state().unwrap();
    (
        f32::from_le_bytes(s[4..8].try_into().unwrap()),
        u32::from_le_bytes(s[20..24].try_into().unwrap()),
    )
}

fn play(c: &mut Cart, frames: usize) {
    let i = Input {
        w: 960.,
        h: 600.,
        ..Default::default()
    };
    for _ in 0..frames {
        c.frame(1. / 60., &i).unwrap();
    }
}

#[test]
fn a_rule_changed_while_it_runs_keeps_the_world_and_a_new_shape_starts_over() {
    let a = build("a", |s| s);
    let fast = build("fast", |s| {
        s.replace("const FOE_SPEED: f32 = 2.2;", "const FOE_SPEED: f32 = 6.0;")
    });
    let wider = build("wider", |s| {
        s.replace("seed: u32,", "seed: u32, extra: [u32; 4],")
    });

    let mut c = Cart::new(&a, &[], Limits::default()).unwrap();
    c.init().unwrap();
    // A hero who stands still dies; the host can make them all but unkillable by writing their life.
    let mut w = c.state().unwrap();
    w[16..20].copy_from_slice(&1e9f32.to_le_bytes());
    assert!(c.set_state(&w));
    play(&mut c, 60 * 20);
    let (t, kills) = clock(&c);
    assert!(
        (t - 20.).abs() < 0.05 && kills > 0,
        "20 s in, {kills} kills"
    );

    assert_eq!(
        c.swap(&fast).unwrap(),
        Swap::Kept,
        "faster foes, same world"
    );
    assert_eq!(clock(&c), (t, kills), "nothing was lost in the swap");
    play(&mut c, 60);
    assert!(
        (clock(&c).0 - (t + 1.)).abs() < 0.05,
        "and the clock runs on"
    );

    assert_eq!(
        c.swap(&wider).unwrap(),
        Swap::Fresh,
        "a new field changes the world's shape"
    );
    assert_eq!(clock(&c), (0., 0), "so it starts over");
}
