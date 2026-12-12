//! `tools/rename.sh` on a small repository: files whose path holds a name move, every name in a text file is
//! rewritten. This file keeps the template's names after a rename (the script skips it), so it still tests the script.

use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.org",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn rename_moves_named_files_and_rewrites_every_name() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/rename.sh");
    let files = [
        ("tools/rename.sh", std::fs::read_to_string(script).unwrap()),
        (
            "packaging/linux/io.github.TerrorSquad.GpuiStack.desktop",
            "Name=GPUI Stack\nIcon=io.github.TerrorSquad.GpuiStack\nExec=gpui-stack %u\n".into(),
        ),
        ("homepage/index.html", "GPUI Stack's own homepage\n".into()),
        (
            "packaging/homebrew/gpui-stack.rb.in",
            "GPUI-Stack-1.0.zip github.com/TerrorSquad/gpui-stack GPUI_STACK_DATA_DIR gpui_stack X-GpuiStack\n\
             https://terrorsquad.github.io/gpui-stack/ brew install --cask terrorsquad/tap/gpui-stack\n\
             <developer id=\"io.github.terrorsquad\"><name>TerrorSquad</name>\n"
                .into(),
        ),
    ];
    for (path, text) in &files {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
    }
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "template"]);
    let out = Command::new("bash")
        .args([
            "tools/rename.sh",
            "Tide Pool",
            "tide-pool",
            "io.github.example.TidePool",
            "example/tide-pool",
        ])
        .env("RENAME_SKIP_BUILD", "1")
        .current_dir(root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    assert!(
        !root
            .join("packaging/linux/io.github.TerrorSquad.GpuiStack.desktop")
            .exists()
    );
    assert!(!root.join("packaging/homebrew/gpui-stack.rb.in").exists());
    assert!(
        !root.join("homepage").exists(),
        "the template's homepage isn't the app's"
    );
    assert_eq!(
        read("packaging/linux/io.github.example.TidePool.desktop"),
        "Name=Tide Pool\nIcon=io.github.example.TidePool\nExec=tide-pool %u\n"
    );
    assert_eq!(
        read("packaging/homebrew/tide-pool.rb.in"),
        "Tide-Pool-1.0.zip github.com/example/tide-pool TIDE_POOL_DATA_DIR tide_pool X-TidePool\n\
         https://example.github.io/tide-pool/ brew install --cask example/tap/tide-pool\n\
         <developer id=\"io.github.example\"><name>example</name>\n"
    );
    assert_eq!(
        read("tools/rename.sh"),
        files[0].1,
        "the script keeps the template's names"
    );
}
