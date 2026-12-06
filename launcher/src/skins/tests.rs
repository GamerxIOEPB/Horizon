use super::*;

/// A skin whose every texel says where it is: red = x, green = y.
fn mapped(height: u32) -> image::RgbaImage {
    image::RgbaImage::from_fn(64, height, |x, y| image::Rgba([x as u8, y as u8, 0, 255]))
}

fn png(img: &image::RgbaImage) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn the_front_view_takes_each_part_from_its_place() {
    let mut skin = mapped(64);
    // No outer layer, except one hat texel.
    for (x, y) in (0..64).flat_map(|x| (0..64).map(move |y| (x, y))) {
        let outer = (40..48).contains(&x) && y < 16
            || (16..56).contains(&x) && (32..48).contains(&y)
            || (0..16).contains(&x) && (48..64).contains(&y)
            || (48..64).contains(&x) && (48..64).contains(&y);
        if outer {
            skin.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
        }
    }
    skin.put_pixel(41, 9, image::Rgba([200, 0, 9, 255]));
    let f = front(&skin, Model::Classic);
    let at = |x: usize, y: usize| f[y * 16 + x];
    assert_eq!(at(4, 0), [8, 8, 0, 255], "head front starts at (8, 8)");
    assert_eq!(at(5, 1), [200, 0, 9, 255], "the hat covers it");
    assert_eq!(at(4, 8), [20, 20, 0, 255], "body");
    assert_eq!(at(0, 8), [44, 20, 0, 255], "right arm");
    assert_eq!(
        at(12, 8),
        [36, 52, 0, 255],
        "left arm, its own on a 64×64 skin"
    );
    assert_eq!(at(8, 20), [20, 52, 0, 255], "left leg");
    let slim = front(&skin, Model::Slim);
    assert_eq!(slim[8 * 16], [0, 0, 0, 0], "slim arms leave a column");
    assert_eq!(slim[8 * 16 + 1], [44, 20, 0, 255]);
}

#[test]
fn an_old_skin_mirrors_its_right_limbs() {
    let f = front(&mapped(32), Model::Classic);
    let at = |x: usize, y: usize| f[y * 16 + x];
    assert_eq!(
        at(12, 8),
        [47, 20, 0, 255],
        "the left arm is the right one mirrored"
    );
    assert_eq!(at(15, 8), [44, 20, 0, 255]);
    assert_eq!(at(8, 20), [7, 20, 0, 255]);
}

#[test]
fn only_skin_and_cape_sizes_are_kept() {
    assert!(read_skin(&png(&mapped(64))).is_ok());
    assert!(read_skin(&png(&mapped(32))).is_ok());
    let big = image::RgbaImage::new(128, 128);
    assert_eq!(
        read_skin(&png(&big)).unwrap_err(),
        "A skin is 64×64 (or the older 64×32) pixels; this one is 128×128."
    );
    assert!(read_skin(b"not a png").unwrap_err().contains("isn't a PNG"));
    assert!(read_cape(&png(&mapped(32))).is_ok());
    assert!(read_cape(&png(&image::RgbaImage::new(22, 17))).is_ok());
    assert!(read_cape(&png(&mapped(64))).is_err());
    assert_eq!(cape_front(&mapped(32))[0], [1, 1, 0, 255]);
}

#[test]
fn a_kept_look_reaches_the_game_only_with_its_files() {
    let root = std::env::temp_dir().join(format!("horizon-skins-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let (good, bad) = (root.join("src/alex.png"), root.join("src/big.png"));
    let cape_src = root.join("src/alex.cape.png");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(&good, png(&mapped(64))).unwrap();
    std::fs::write(&bad, png(&image::RgbaImage::new(128, 128))).unwrap();
    std::fs::write(&cape_src, png(&mapped(32))).unwrap();
    let look = |dir: &Path| {
        env(
            dir,
            "Alex",
            &Look {
                model: Model::Slim,
                skin: true,
                cape: true,
            },
        )
    };
    // Nothing kept yet: the game gets nothing, though the look says otherwise.
    assert!(look(&root).is_empty());
    keep(&root, "alex", &good, false).unwrap();
    keep(&root, "alex", &cape_src, true).unwrap();
    let said = look(&root);
    assert_eq!(
        said,
        vec![
            (
                SKIN_ENV,
                root.join("alex.png").to_string_lossy().into_owned()
            ),
            (MODEL_ENV, "slim".to_string()),
            (
                CAPE_ENV,
                root.join("alex.cape.png").to_string_lossy().into_owned()
            ),
        ]
    );
    // A skin too big is refused before anything is written over the good one.
    assert!(keep(&root, "alex", &bad, false).is_err());
    assert!(read_skin(&std::fs::read(root.join("alex.png")).unwrap()).is_ok());
    // A cape too big: the same.
    assert!(keep(&root, "alex", &bad, true).is_err());
    forget(&root, "ALEX");
    assert!(!root.join("alex.png").exists() && !root.join("alex.cape.png").exists());
    assert!(look(&root).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}
