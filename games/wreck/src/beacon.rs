// Wild Wreck · Lanternkit https://github.com/bboxy450/lanternkit
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
pub fn build(mut emit: impl FnMut([i32; 3], u8, u32)) {
    // Front elevation. Both faces carry the same inlay over a basalt core.
    let rows = [
        "       *       ",
        "      ***      ",
        "  *   g*g   *  ",
        " *** ##g## *** ",
        " #g##gg*gg##g# ",
        "  ###     ###  ",
        " #gg       gg# ",
        " #*#       #*# ",
        " #**       **# ",
        " **#       #** ",
        " #*#       #*# ",
        " #**       **# ",
        " #*#       #*# ",
        " #g#       #g# ",
        "##gg       gg##",
        "#####     #####",
        "#####     #####",
    ];
    for (y, row) in rows.iter().rev().enumerate() {
        for (i, mark) in row.bytes().enumerate() {
            if mark == b' ' {
                continue;
            }
            let depth = if y < 2 { 2 } else { 1 };
            for z in -depth..=depth {
                let (material, rgb) = match mark {
                    b'*' if y >= 13 => (6, 0x91ffff),
                    _ if z == 0 => (0, 0x29304c),
                    b'*' => (6, 0x13edff),
                    b'g' => (2, 0xffbf44),
                    _ => (0, 0x495275),
                };
                emit([i as i32 - 7, y as i32, z], material, rgb);
            }
        }
    }
}

#[test]
fn walkable_and_grounded() {
    use std::collections::HashSet;
    let mut blocks = HashSet::new();
    build(|p @ [x, y, z], material, rgb| {
        assert!(blocks.insert(p), "duplicate {p:?}");
        assert!(x.abs() <= 7 && (0..17).contains(&y) && z.abs() <= 2);
        assert!(x.abs() >= 3 || y >= 11, "blocked passage {p:?}");
        assert!(material <= 6 && rgb <= 0xffffff);
    });
    assert!(blocks.len() < 500);
    let mut stack = vec![[-5, 0, 0]];
    assert!(blocks.remove(&stack[0]));
    while let Some(p) = stack.pop() {
        for axis in 0..3 {
            for step in [-1, 1] {
                let mut next = p;
                next[axis] += step;
                if blocks.remove(&next) {
                    stack.push(next);
                }
            }
        }
    }
    assert!(blocks.is_empty(), "disconnected {blocks:?}");
}
