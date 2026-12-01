use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

fn main() -> io::Result<()> {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let src = root.join("src");
    println!("cargo:rerun-if-changed=src");

    let mut solutions = Vec::new();
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(day) = name.to_str().and_then(|name| name.strip_prefix("day-")) else {
            continue;
        };
        let Ok(day) = day.parse::<u32>() else {
            continue;
        };
        if day == 0 || name.to_str() != Some(&format!("day-{day}")) {
            continue;
        }

        for part in [1, 2] {
            let path = entry.path().join(format!("part{part}.rs"));
            if path.is_file() {
                solutions.push((day, part, path));
            }
        }
    }
    solutions.sort();

    // A path attribute lets Rust compile the hyphenated day directories as modules.
    let mut modules = String::new();
    let mut entries = String::new();
    for (day, part, path) in solutions {
        let module = format!("day_{day}_part_{part}");
        modules.push_str(&format!("#[path = {path:?}]\nmod {module};\n"));
        entries.push_str(&format!("    ({day}, {part}, {module}::solve),\n"));
    }
    let registry = format!("{modules}\nconst SOLVERS: &[(u32, u32, Solver)] = &[\n{entries}];\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("solutions.rs"), registry)
}
