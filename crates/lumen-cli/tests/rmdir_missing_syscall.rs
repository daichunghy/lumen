use std::{fs, process::Command};

#[test]
fn rmdir_missing_recursive_reports_lstat_syscall() {
    let root =
        std::env::temp_dir().join(format!("lumen-rmdir_missing_syscall-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(
        root.join("main.mjs"),
        r#"
    import fs from "node:fs";
    for (const [label, fn] of [
      ["rmdirSync recursive", () => fs.rmdirSync("missing", { recursive: true })],
      ["rmSync", () => fs.rmSync("missing")],
      ["rmSync recursive", () => fs.rmSync("missing", { recursive: true })],
    ]) {
      let err;
      try { fn(); } catch (e) { err = e; }
      if (err?.code !== "ENOENT" || err.syscall !== "lstat") {
        throw Error(`${label}: got code=${err?.code} syscall=${err?.syscall}`);
      }
    }
    fs.rmSync("missing", { recursive: true, force: true });
    "#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-cli"))
        .current_dir(&root)
        .arg("main.mjs")
        .output()
        .unwrap();
    fs::remove_dir_all(root).unwrap();
    assert!(output.status.success(), "{output:?}");
}
