//! Run the redistributable drawing always; opt in to private photo regressions
//! with DOTWAKE_PHOTO_DIR containing image-1.png, image-2.png and image-3.png.
use image::{AnimationDecoder, codecs::gif::GifDecoder};
use std::io::BufReader;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};
static ID: AtomicUsize = AtomicUsize::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = env::temp_dir().join(format!(
            "dotwake-test-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn cli(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dotwake"))
        .args(args)
        .env("PATH", "")
        .output()
        .unwrap()
}
fn ok(a: &[&Path]) {
    let o = cli(a);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}
fn scene(file: &Path) -> serde_json::Value {
    let html = fs::read_to_string(file).unwrap();
    let raw = html
        .split_once("<script id=\"art\" type=\"application/json\">")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    serde_json::from_str(raw).unwrap()
}
/// JSON represents integral coordinates both as 8 and 8.0. The browser uses
/// IEEE-754 numbers for either spelling; compare with exactly those semantics.
fn same_scene(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value::*;
    match (a, b) {
        (Number(x), Number(y)) => x.as_f64() == y.as_f64(),
        (Array(x), Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(u, v)| same_scene(u, v))
        }
        (Object(x), Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, u)| y.get(k).is_some_and(|v| same_scene(u, v)))
        }
        _ => a == b,
    }
}
fn study(name: &str, photo: &Path, width: &str, frames: usize, limit: f64) {
    let original = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name);
    let tmp = Temp::new();
    let out = tmp.0.join("art");
    let page = out.join("interactive.html");
    ok(&[
        "render".as_ref(),
        photo,
        &original.join("recipe.json"),
        &out,
    ]);
    for file in ["print.png", "values.png"] {
        let a = image::open(original.join(file)).unwrap().into_rgb8();
        let b = image::open(out.join(file)).unwrap().into_rgb8();
        assert!(a == b, "{name}: {file} differs");
    }
    assert!(
        same_scene(&scene(&page), &scene(&original.join("interactive.html"))),
        "{name}: scene differs"
    );
    let gif = out.join("preview.gif");
    ok(&[
        "preview".as_ref(),
        &page,
        &gif,
        "--width".as_ref(),
        width.as_ref(),
        "--fps".as_ref(),
        "15".as_ref(),
    ]);
    let read = |p: PathBuf| {
        GifDecoder::new(BufReader::new(fs::File::open(p).unwrap()))
            .unwrap()
            .into_frames()
    };
    let mut a = read(original.join("preview.gif"));
    let mut b = read(gif);
    for idx in 0..frames {
        let (x, y) = (a.next().unwrap().unwrap(), b.next().unwrap().unwrap());
        assert_eq!(x.delay(), y.delay());
        assert_eq!(x.buffer().dimensions(), y.buffer().dimensions());
        let mut total = 0u64;
        for (p, q) in x.buffer().pixels().zip(y.buffer().pixels()) {
            for c in 0..3 {
                total += p[c].abs_diff(q[c]) as u64
            }
        }
        let error = total as f64 / (3 * (x.buffer().width() * x.buffer().height())) as f64;
        assert!(
            error < limit,
            "{name} frame {idx}: RGB MAE {error} ≥ {limit}"
        );
    }
    assert!(a.next().is_none() && b.next().is_none());
}
#[test]
fn boat() {
    study(
        "paper-boat",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/paper-boat/source.png"),
        "560",
        90,
        1.0,
    )
}
#[test]
fn private_photos_if_available() {
    if let Some(path) = env::var_os("DOTWAKE_PHOTO_DIR") {
        let p = PathBuf::from(path);
        for (i, (n, max)) in [
            ("leaf-shadow", 1.2),
            ("under-the-brim", 2.6),
            ("viaduct-bend", 3.2),
        ]
        .into_iter()
        .enumerate()
        {
            study(n, &p.join(format!("image-{}.png", i + 1)), "420", 120, max);
        }
    }
}
#[test]
fn install_is_local_and_preserves_edits() {
    for (agent, root) in [
        ("dsh", ".dsh"),
        ("claude-code", ".claude"),
        ("codex", ".agents"),
        ("antigravity", ".agents"),
        ("generic", ".agents"),
    ] {
        let t = Temp::new();
        let args: [&Path; 5] = [
            "install".as_ref(),
            "--agent".as_ref(),
            agent.as_ref(),
            "--project".as_ref(),
            &t.0,
        ];
        ok(&args);
        ok(&args);
        let dir = t.0.join(root).join("skills/dotwake");
        let exe = dir
            .join("bin")
            .join(format!("dotwake{}", env::consts::EXE_SUFFIX));
        assert!(
            Command::new(exe)
                .arg("--version")
                .env("PATH", "")
                .status()
                .unwrap()
                .success()
        );
        fs::write(dir.join("SKILL.md"), "personal note").unwrap();
        assert!(!cli(&args).status.success());
        assert_eq!(
            fs::read_to_string(dir.join("SKILL.md")).unwrap(),
            "personal note"
        );
    }
}

#[test]
fn static_print_and_invalid_scene_do_not_overwrite_files() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/paper-boat");
    let tmp = Temp::new();
    let out = tmp.0.join("static");
    let args: [&Path; 6] = [
        "render".as_ref(),
        &examples.join("source.png"),
        &examples.join("recipe.json"),
        &out,
        "--mode".as_ref(),
        "static".as_ref(),
    ];
    ok(&args);
    assert!(out.join("print.png").is_file() && !out.join("interactive.html").exists());
    assert!(!cli(&args).status.success());
    let mut data = scene(&examples.join("interactive.html"));
    data["dots"] = "!!!".into();
    let input = tmp.0.join("invalid.html");
    fs::write(
        &input,
        format!("<script id=\"art\" type=\"application/json\">{data}</script>"),
    )
    .unwrap();
    let gif = out.join("preview.gif");
    assert!(!cli(&["preview".as_ref(), &input, &gif]).status.success());
    assert!(!gif.exists());
}
