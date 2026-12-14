use std::io::{self, Read as _, Write as _};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
    if borrowed == ["operation", "--json"] {
        let mut input = Vec::new();
        let cap = mathema_frontend::operation::MAX_INPUT_BYTES as u64 + 1;
        if let Err(error) = io::stdin().take(cap).read_to_end(&mut input) {
            let _ = writeln!(io::stderr(), "error: operation input: {error}");
            std::process::exit(2);
        }
        println!("{}", mathematishia_cli::operation_json(&input));
        return;
    }
    match mathematishia_cli::run(&borrowed) {
        Ok(output) => println!("{output}"),
        Err(error) => {
            let _ = writeln!(io::stderr(), "error: {error}");
            std::process::exit(2);
        }
    }
}
