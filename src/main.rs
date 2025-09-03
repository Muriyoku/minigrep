use std::{env, error::Error, fs, process};
use minigrep::{search, search_insensitive};

fn main() {
    // use std::env::args_os to invalid Unicode text. 
    let args: Vec<String> = env::args().collect();

    let config: Config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e ) = run(config) {
        eprintln!("An error occuried during the process: {}", e);
        process::exit(1);
    };
}

struct Config {
    path: String,
    query: String,
    ignore_case: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("No Enough Arguments");
        };

        let query: String = args[1].clone();
        let path: String = args[2].clone();

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        return Ok(Config {path, query, ignore_case});
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let content: String = fs::read_to_string(config.path)?;

    let result: Vec<&str> = if config.ignore_case {
        search_insensitive(&config.query, &content)
    } else {
        search(&config.query, &content)
    };

    for line in result {
        println!("{}", line);
    }

    return Ok(());
}