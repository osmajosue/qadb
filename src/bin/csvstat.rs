fn main() {
    let path = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&path).unwrap();

    let line_count = contents.lines().count();

    if line_count == 0 {
        eprintln!("error: {path} is empty (no header row)");
        std::process::exit(1);
    }
    let rows = line_count - 1;
    println!("rows: {rows}");
}
