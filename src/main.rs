use std::env; 
use std::process; 
use cli_app::Config;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args).unwrap_or_else(|err| {
        println!("Error parsing arguments: {}", err);
        process::exit(1);
    });
    if let Err(e) = cli_app::run(config) {
        println!("Application Error: {} ", e);
        process::exit(1);
    }
}
