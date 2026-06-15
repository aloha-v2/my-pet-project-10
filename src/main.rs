use std::io::{self, Write};
use std::fs::{self, File};

fn main() -> io::Result<()> {
    fs::create_dir_all("projects")?;

    let mut rust = File::create("projects/rust.txt")?;
    let mut git = File::create("projects/git.txt")?;
    let mut linux = File::create("projects/linux.txt")?;

    rust.write_all("bebebebeb вдылравыолф".as_bytes())?;
    git.write_all("мойо содиржимойо".as_bytes())?;
    linux.write_all("GER волдфыовлаыв".as_bytes())?;

    fs::create_dir_all("backup")?;

    fs::copy("projects/rust.txt", "backup/rust_backup.txt")?;
    fs::copy("projects/git.txt", "backup/git_backup.txt")?;
    fs::copy("projects/linux.txt", "backup/linux_backup.txt")?;

    let projects_count = fs::read_dir("projects")?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .count();

    let backup_count = fs::read_dir("backup")?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .count();

    println!("количество файлов в папке projects: {}", projects_count);
    println!("количество файлов в папке backup: {}", backup_count);

    Ok(())
}