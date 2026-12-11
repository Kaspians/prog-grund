use std::{
    fs::{OpenOptions, remove_file},
    io::{self, Read, Write},
};

const EUREKA_TXT_PATH: &str = "src/lab05/assets_eureka/eureka.txt";
const EUREKA_HELP_PATH: &str = "src/lab05/assets_eureka/help.md";

fn asking(prompt: &str) -> io::Result<String> {
    print!("{prompt}\n> ");
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;

    Ok(buf.trim().to_string())
}

fn append_path(content: &str, path: &str) -> io::Result<()> {
    let mut fd = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(path)?;
    fd.write((content.to_string() + "\n").as_bytes())?;
    Ok(())
}
fn read_path(path: &str) -> io::Result<String> {
    let mut fd = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)?;
    let mut buf = String::new();
    fd.read_to_string(&mut buf)?;
    Ok(buf)
}

fn do_add() -> io::Result<()> {
    let content = asking("Eureka?")?;
    append_path(&content, EUREKA_TXT_PATH)?;
    Ok(())
}
fn do_del(index: usize) -> io::Result<()> {
    let txt = read_path(EUREKA_TXT_PATH)?;
    let temp_path = ".eureka.txt.tmp";
    let mut temp_fd = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(temp_path)?;
    let mut deleted_entry: &str = "";
    for (i, entry) in txt.lines().enumerate() {
        if i != index {
            temp_fd.write_all((entry.to_string() + "\n").as_bytes())?;
        } else {
            deleted_entry = entry;
        }
    }
    let buf = read_path(temp_path)?;
    match OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(true)
        .open(EUREKA_TXT_PATH)
    {
        Ok(mut fd) => fd.write_all(&buf.as_bytes())?,
        Err(e) => eprintln!("del err: {e:?}"),
    }
    remove_file(temp_path)?;
    println!(r#"Deleted entry: {index}. "{deleted_entry}""#);
    Ok(())
}
fn do_ls() -> io::Result<()> {
    println!("--- ls ---");
    for (i, line) in (read_path(EUREKA_TXT_PATH)?).lines().enumerate() {
        println!("{i}. {line}");
    }
    println!("---");
    Ok(())
}
fn do_help() -> io::Result<()> {
    println!("--- help ---");
    println!("{}", read_path(EUREKA_HELP_PATH)?);
    println!("---");
    Ok(())
}
fn do_what(ask: &str) {
    println!("What is this? <{ask}>");
}

pub fn run() -> io::Result<()> {
    while let Ok(ask) = asking("What u wanna do?\nadd\tdel\tls\thelp\t<enter>") {
        match ask.as_str() {
            "add" => do_add()?,
            "del" => {
                let index = asking("index?")?;
                let index = index.parse::<usize>().unwrap();
                do_del(index)?
            }
            "ls" => do_ls()?,
            "help" => do_help()?,
            "" => break,
            _ => do_what(&ask),
        }
    }
    Ok(())
}
