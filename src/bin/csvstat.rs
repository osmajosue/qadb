fn main() {
    let path = std::env::args().nth(1).unwrap();
    let contents = std::fs::read_to_string(&path).unwrap();

    let lines: Vec<&str> = contents.lines().collect();

    let line_count = lines.len();

    if line_count == 0 {
        eprintln!("error: {path} is empty (no header row)");
        std::process::exit(1);
    }

    let rows = line_count - 1;
    println!("Rows: {rows}");

    let header = lines[0];

    for col_name in header.split(",") {
        println!("Column Name: {col_name}");
    }

    for line in &lines[1..] {
        let values: Vec<&str> = line.split(',').collect();
        println!("Row: {:?}", values);
    }
}
