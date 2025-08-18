use cargo_craft::{Craft, ExecutionResult::{Ok, Err}};

fn main() {
    match Craft::main() {
        Ok(_) => {
        },
        Err(mut receipt, error) => {
            receipt.errors.push(error);
            receipt.write_receipt().is_ok();
            eprintln!("{error}");
            std::process::exit(101);
        }
    }
}
