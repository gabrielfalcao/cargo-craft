use cargo_craft::cli::Craft;

fn main() {
    match Craft::main() {
        Ok(_) => {},
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(101);
        }
    }
}
