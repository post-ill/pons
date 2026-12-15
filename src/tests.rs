use super::*;
use serde_json::json;
use tempfile::tempdir;

#[test]
fn default_project_preserves_mappings_and_removes_rogen() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join(CONFIG), include_str!("default.json")).unwrap();
    assert_eq!(prepare(root).unwrap(), Path::new("rogen"));
    let generated: Value = serde_json::from_slice(&fs::read(root.join(PROJECT)).unwrap()).unwrap();
    let mut expected: Value = serde_json::from_str(include_str!("default.json")).unwrap();
    expected.as_object_mut().unwrap().remove("rogen");
    assert_eq!(generated, expected);
    for folder in ["Shared", "Client", "Server"] {
        assert!(root.join("pons/src").join(folder).is_dir());
    }
}

#[test]
fn invalid_rogen_does_not_write_a_project() {
    let dir = tempdir().unwrap();
    for config in ["{}", r#"{"rogen":false}"#, "invalid"] {
        fs::write(dir.path().join(CONFIG), config).unwrap();
        assert!(prepare(dir.path()).is_err());
        assert!(!dir.path().join(PROJECT).exists());
    }
}

#[test]
fn only_lua_and_luau_paths_are_files() {
    let dir = tempdir().unwrap();
    let tree = json!({
        "A": {"$path": "a/init.lua"},
        "B": {"$path": {"optional": "b/init.luau"}},
        "C": {"$path": "folder.json"}
    });
    create_folders(&tree, dir.path()).unwrap();
    for folder in ["a", "b", "folder.json"] {
        assert!(dir.path().join(folder).is_dir());
    }
    assert!(!dir.path().join("a/init.lua").exists());
    assert!(!dir.path().join("b/init.luau").exists());
}

#[test]
fn external_mappings_are_left_alone() {
    let dir = tempdir().unwrap();
    let tree = json!({
        "A": {"$path": "../packages"},
        "B": {"$path": dir.path().join("absolute")}
    });
    create_folders(&tree, &dir.path().join(TARGET)).unwrap();
    assert!(!dir.path().join("packages").exists());
    assert!(!dir.path().join("absolute").exists());
}

#[test]
fn ignore_rules_are_appended_once() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(".gitignore");
    fs::write(&path, "dist/").unwrap();
    ensure_gitignore(&path).unwrap();
    ensure_gitignore(&path).unwrap();
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "dist/\n/pons.rbxm\n/pons/\n"
    );
}

#[test]
fn legacy_ignore_rules_are_preserved() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(".gitignore");
    let original = "pons.rbxm\npons\n";
    fs::write(&path, original).unwrap();
    ensure_gitignore(&path).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), original);
}

#[test]
fn release_version_matches_cargo() {
    assert_eq!(include_str!("../VERSION").trim(), env!("CARGO_PKG_VERSION"));
}

#[test]
fn nested_mappings_create_the_full_path() {
    let dir = tempdir().unwrap();
    let tree = json!({"StarterPlayer":{"StarterPlayerScripts":{"Client":{"Greeter":{
        "$path":"src/Client/Greeter"
    }}}}});
    create_folders(&tree, dir.path()).unwrap();
    assert!(dir.path().join("src/Client/Greeter").is_dir());
}

#[test]
fn repeated_preparation_preserves_synced_files() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join(CONFIG), include_str!("default.json")).unwrap();
    prepare(root).unwrap();
    let project = fs::read(root.join(PROJECT)).unwrap();
    let module = root.join("pons/src/Shared/Greeting.luau");
    fs::write(&module, "return true").unwrap();
    prepare(root).unwrap();
    assert_eq!(fs::read(root.join(PROJECT)).unwrap(), project);
    assert_eq!(fs::read_to_string(module).unwrap(), "return true");
}

#[test]
fn creates_missing_gitignore() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(".gitignore");
    ensure_gitignore(&path).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "/pons.rbxm\n/pons/\n");
}

#[cfg(unix)]
mod pipeline {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Mutex;

    static PIPELINE_LOCK: Mutex<()> = Mutex::new(());

    fn fake_rogen(fail_on: &str) -> tempfile::TempDir {
        let dir = tempdir().unwrap();
        let bin = dir.path().join("rogen");
        fs::write(
            &bin,
            format!(
                "#!/bin/sh\necho \"$*\" >> calls\nif [ \"$1\" = '{fail_on}' ]; then exit 42; fi\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(
            dir.path().join(CONFIG),
            json!({"rogen":bin,"tree":{}}).to_string(),
        )
        .unwrap();
        dir
    }

    #[test]
    fn builds_before_syncback() {
        let _guard = PIPELINE_LOCK.lock().unwrap();
        let dir = fake_rogen("");
        sync(dir.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("calls")).unwrap(),
            "build -o pons.rbxm\nsyncback pons/pons.project.json -i pons.rbxm -y\n"
        );
    }

    #[test]
    fn failed_build_skips_syncback() {
        let _guard = PIPELINE_LOCK.lock().unwrap();
        let dir = fake_rogen("build");
        assert!(sync(dir.path()).is_err());
        assert_eq!(
            fs::read_to_string(dir.path().join("calls")).unwrap(),
            "build -o pons.rbxm\n"
        );
    }

    #[test]
    fn reports_failed_syncback_and_exit_code() {
        let _guard = PIPELINE_LOCK.lock().unwrap();
        let dir = fake_rogen("syncback");
        let error = sync(dir.path()).unwrap_err().to_string();
        assert!(
            error.contains("syncback") && error.contains("42"),
            "{error}"
        );
    }
}
