use crate::advent_of_code::day::Day;
use std::collections::{HashMap, HashSet};
use std::convert::TryFrom;

pub struct Day7;

impl Day for Day7 {
    fn run(&self) {
        println!("  │  ├─ Day 7: No Space Left On Device");

        let path = "input/advent_of_code/Y2022/D7.txt";
        let input = std::fs::read_to_string(path).unwrap();
        let commands = input.lines().collect::<Vec<&str>>();

        let mut directories: HashMap<String, Directory> = HashMap::new();

        let mut dir_stack = Vec::new();
        let mut i = 0;

        while i < commands.len() {
            let c = Command::try_from(commands[i]).unwrap();
            match c {
                Command::CD(move_to_dir) => match move_to_dir.as_str() {
                    ".." => {
                        if !dir_stack.is_empty() {
                            dir_stack.pop();
                        }
                    }
                    "/" => {
                        while !dir_stack.is_empty() {
                            dir_stack.pop();
                        }
                    }
                    other => dir_stack.push(other.to_string()),
                },
                Command::LS => {
                    let mut path = dir_stack.join("/");
                    path = match path.is_empty() {
                        true => "/".to_string(),
                        false => format!("/{}", path),
                    };

                    let entry = directories.entry(path.clone()).or_insert(Directory {
                        path: path.clone(),
                        child_directories: HashSet::new(),
                        files_size: 0,
                    });

                    while i + 1 < commands.len() && !commands[i + 1].starts_with("$") {
                        i += 1;
                        match LsOutput::try_from(commands[i]) {
                            Ok(ls_output) => match ls_output {
                                LsOutput::Dir(dir) => {
                                    let sub_path = match path == "/" {
                                        true => format!("/{}", dir),
                                        false => format!("{}/{}", path, dir),
                                    };
                                    entry.child_directories.insert(sub_path);
                                }
                                LsOutput::File(size, _) => entry.files_size += size,
                            },
                            Err(error) => {
                                println!("{}", error);
                            }
                        }
                    }
                }
            }
            i += 1;
        }

        let mut dir_sizes = HashMap::new();
        println!(
            "  │  │  ├─  Part 1: {}",
            directories
                .keys()
                .map(|k| calculate_directory_size(k, &directories, &mut dir_sizes))
                .filter(|size| size <= &100_000)
                .sum::<usize>()
        );

        let occupied = dir_sizes.get("/").unwrap();
        let free = 70000000 - occupied;
        let needed = 30000000 - free;
        println!(
            "  │  │  └─  Part 2: {}",
            dir_sizes
                .values()
                .filter(|&&size| size > needed)
                .min()
                .unwrap()
        );
    }
}

fn calculate_directory_size(
    from: &str,
    directories: &HashMap<String, Directory>,
    sizes: &mut HashMap<String, usize>,
) -> usize {
    let directory = directories.get(from).unwrap();
    let size = directory.files_size
        + directory
            .child_directories
            .iter()
            .map(|child| calculate_directory_size(child, directories, sizes))
            .sum::<usize>();
    sizes.insert(from.to_string(), size);
    size
}

struct Directory {
    path: String,
    child_directories: HashSet<String>,
    files_size: usize,
}

struct File {
    name: String,
    size: usize,
}

enum Command {
    LS,
    CD(String),
}

enum LsOutput {
    Dir(String),
    File(usize, String),
}

impl TryFrom<&str> for LsOutput {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.split_once(' ') {
            Some(("dir", name)) => Ok(LsOutput::Dir(String::from(name))),
            Some((size, name)) => Ok(LsOutput::File(
                size.parse::<usize>().unwrap(),
                String::from(name),
            )),
            _ => Err("Invalid LS command".to_string()),
        }
    }
}

impl TryFrom<&str> for Command {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts: Vec<&str> = value.split_whitespace().collect();
        match parts.as_slice() {
            ["$", "ls"] => Ok(Command::LS),
            ["$", "cd", dir] => Ok(Command::CD(dir.to_string())),
            _ => Err(format!("Unknown command: {}", value)),
        }
    }
}
