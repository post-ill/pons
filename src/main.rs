use std::{
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
    process::Command,
    time::Duration,
};

use notify::{EventKind, RecursiveMode, Watcher};
use serde_json::Value;

const BINARY: &str = "pons.rbxm";
const CONFIG: &str = "pons.json";
const TARGET: &str = "pons";
const PROJECT: &str = "pons/pons.project.json";
const SOURCE: &str = "src";

fn create_folders(node: &Value, target: &Path) -> io::Result<()> {
    let Some(map) = node.as_object() else {
        return Ok(());
    };

    if let Some(value) = map.get("$path")
        && let Some(path) = value.as_str().or_else(|| value["optional"].as_str())
    {
        let path = Path::new(path);
        if path
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        {
            let mut dir = target.join(path);
            if matches!(
                dir.extension().and_then(|s| s.to_str()),
                Some("lua" | "luau")
            ) {
                dir.pop();
            }
            fs::create_dir_all(dir)?;
        }
    }

    for child in map.values() {
        create_folders(child, target)?;
    }
    Ok(())
}

fn prepare(root: &Path) -> io::Result<PathBuf> {
    let mut project: Value = serde_json::from_str(&fs::read_to_string(root.join(CONFIG))?)?;
    let Some(Value::String(rogen)) = project.as_object_mut().and_then(|map| map.remove("rogen"))
    else {
        return Err(io::Error::other(
            "pons.json requires a string field named rogen",
        ));
    };

    let target = root.join(TARGET);
    fs::create_dir_all(&target)?;
    create_folders(&project["tree"], &target)?;
    fs::write(root.join(PROJECT), serde_json::to_string_pretty(&project)?)?;

    if let Some(rest) = rogen.strip_prefix("~/")
        && let Some(home) = std::env::var_os("HOME")
    {
        return Ok(PathBuf::from(home).join(rest));
    }
    Ok(rogen.into())
}

fn run_rogen(root: &Path, rogen: &Path, args: &[&str]) -> io::Result<()> {
    let status = Command::new(rogen)
        .current_dir(root)
        .args(args)
        .status()
        .map_err(|e| io::Error::new(e.kind(), format!("failed to run {}: {e}", rogen.display())))?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "rogen {} failed ({status})",
            args.join(" ")
        )));
    }
    Ok(())
}

fn sync(root: &Path) -> io::Result<()> {
    let rogen = prepare(root)?;
    run_rogen(root, &rogen, &["build", "-o", BINARY])?;
    run_rogen(root, &rogen, &["syncback", PROJECT, "-i", BINARY, "-y"])
}

fn ensure_gitignore(path: &Path) -> io::Result<()> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };

    let mut additions = String::new();
    for (old, entry) in [(BINARY, "/pons.rbxm"), (TARGET, "/pons/")] {
        if !content
            .lines()
            .any(|line| [old, entry].contains(&line.trim()))
        {
            additions.push_str(entry);
            additions.push('\n');
        }
    }
    if !additions.is_empty() {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        if !content.is_empty() && !content.ends_with('\n') {
            writeln!(file)?;
        }
        write!(file, "{additions}")?;
    }
    Ok(())
}

fn main() -> notify::Result<()> {
    if !Path::new(CONFIG).exists() {
        fs::write(CONFIG, include_str!("default.json"))?;
        println!("[pons] Created pons.json. Configure your mappings and run again.");
        return Ok(());
    }

    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    watcher.watch(Path::new(SOURCE), RecursiveMode::Recursive)?;

    ensure_gitignore(Path::new(".gitignore"))?;
    sync(Path::new("."))?;
    println!("[pons] watching {SOURCE}/, press Ctrl+C to stop");

    for result in &rx {
        match result {
            Ok(event) if !matches!(event.kind, EventKind::Access(_)) => {
                std::thread::sleep(Duration::from_millis(100));
                for _ in rx.try_iter() {}
                if let Err(e) = sync(Path::new(".")) {
                    eprintln!("[pons] sync failed: {e}");
                }
            }
            Ok(_) => {}
            Err(e) => eprintln!("[pons] watch failed: {e}"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
