use arg_parser::parse_args;
fn main() {
    let args: Vec<String> = std::env::args().collect();

    match parse_args(&args[1..]) {
        Ok(parsed) => {
            println!("{:#?}", parsed);

            if parsed.get_bool("verbose") {
                println!("Verbose mode enabled");
            }

            if let Some(name) = parsed.get_one("name") {
                println!("Name: {}", name);
            }
        }
        Err(e) => {
            eprintln!("error: parsing args: {}", e);
            std::process::exit(1);
        }
    }
}
