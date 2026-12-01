use std::env;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

include!(concat!(env!("OUT_DIR"), "/solutions.rs"));

type Solver = fn(&str) -> String;

const USAGE: &str = "Usage:\n  ./aoc setup --day N\n  ./aoc run --day N [--part 1|2]";
const PART_TEMPLATE: &str = r#"pub fn solve(_input: &str) -> String {
    todo!("Solve this part")
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    #[ignore = "fill in the sample and implement solve first"]
    fn sample() {
        let input = "sample input";
        assert_eq!(solve(input), "expected answer");
    }
}
"#;

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("aoc: {error}");
            ExitCode::FAILURE
        }
    }
}

fn execute() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let command = args.next();
    let command = match command.as_deref() {
        None | Some("-h" | "--help") => {
            println!("{USAGE}");
            return Ok(());
        }
        Some(command @ ("setup" | "run")) => command,
        Some(command) => return Err(format!("unknown command {command:?}\n{USAGE}").into()),
    };

    let mut day = None;
    let mut part = None;
    while let Some(flag) = args.next() {
        let slot = match flag.as_str() {
            "--day" => &mut day,
            "--part" if command == "run" => &mut part,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("unexpected argument {flag:?}\n{USAGE}").into()),
        };
        if slot.is_some() {
            return Err(format!("{flag} may only be supplied once").into());
        }
        let value = args
            .next()
            .and_then(|value| value.parse::<u32>().ok())
            .filter(|&value| value > 0)
            .ok_or_else(|| format!("{flag} requires a positive integer"))?;
        *slot = Some(value);
    }

    let day = day.ok_or("missing required argument --day")?;
    let relative_dir = format!("src/day-{day}");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&relative_dir);
    if command == "setup" {
        setup(&dir)?;
        println!("{relative_dir} is ready");
        return Ok(());
    }

    let (solve, second_solver) = match part {
        None => (find_solver(day, 1)?, Some(find_solver(day, 2)?)),
        Some(part @ (1 | 2)) => (find_solver(day, part)?, None),
        Some(_) => return Err("--part must be 1 or 2".into()),
    };
    let input = fs::read_to_string(dir.join("input.txt"))
        .map_err(|error| format!("could not read {relative_dir}/input.txt: {error}"))?;
    if let Some(solve_part_two) = second_solver {
        println!("part-1: {}", solve(&input));
        println!("part-2: {}", solve_part_two(&input));
    } else {
        println!("{}", solve(&input));
    }
    Ok(())
}

fn find_solver(day: u32, part: u32) -> Result<Solver, String> {
    SOLVERS
        .iter()
        .find_map(|&(solution_day, solution_part, solve)| {
            (day == solution_day && part == solution_part).then_some(solve)
        })
        .ok_or_else(|| {
            format!("missing src/day-{day}/part{part}.rs. Run ./aoc setup --day {day} first")
        })
}

fn setup(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, contents) in [
        ("input.txt", ""),
        ("part1.rs", PART_TEMPLATE),
        ("part2.rs", PART_TEMPLATE),
    ] {
        let path = dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => file.write_all(contents.as_bytes())?,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && path.is_file() => {}
            Err(error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!("could not create {}: {error}", path.display()),
                ));
            }
        }
    }
    Ok(())
}
