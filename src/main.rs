use std::{env, fs, io, path::PathBuf};

use chrono::Local;

fn check_file(path: &PathBuf) -> io::Result<u16> {
    let contents = fs::read_to_string(path)?;
    let mut count = 0;
    for line in contents.lines() {
        let line = line.trim_start();
        if line.starts_with("- [ ]") {
            count += 1;
        }
    }
    Ok(count)
}

const CACHE_FILE: &str = "/tmp/tasks_check";

fn main() -> Result<(), String> {
    let current_ts = Local::now().timestamp();
    let have_cached = fs::exists(CACHE_FILE).map_err(|err| {
        format!("Could not check {}: {}", CACHE_FILE, err)
    })?;
    if have_cached {
        let contents = fs::read_to_string(CACHE_FILE).map_err(|err| {
            format!("Could not read {}: {}", CACHE_FILE, err)
        })?;
        let (ts, count_text) = contents.split_once(':').ok_or_else(|| {
            "Malformed cache file"
        })?;
        let ts: i64 = ts.parse().map_err(|_| {
            "Malformed timestamp"
        })?;
        if current_ts - ts < 3600 {
            println!("There are {count_text} unfinished tasks");
            return Ok(());
        }
    }

    let mut args = env::args();
    args.next();
    let root = args.next().ok_or_else(|| {
        "Provide a path!"
    })?;
    let iter = fs::read_dir(&root).map_err(|err| {
        format!("Could not open directory {}: {}", &root, err)
    })?;
    let mut count: u16 = 0;
    for entry in iter {
        let Ok(entry) = entry else {
            continue;
        };
        let path = entry.path();
        if path.is_file() {
            count += check_file(&path).map_err(|err| {
                eprintln!("Could not check file {}: {}", path.to_str().unwrap_or(""), err);
            }).unwrap_or(0);
        }
    }
    let count_text = match count {
        0 => "no".to_string(),
        count => count.to_string()
    };
    println!("There are {count_text} unfinished tasks");
    fs::write(CACHE_FILE, format!("{}:{}", current_ts, count_text)).map_err(|err| {
        format!("Could not write to {}: {}", CACHE_FILE, err)
    })?;
    Ok(())
}
