mod rlp;

use std::env;

use rlp::{parse_items, to_hex, Item};

fn main() {
    let mut args = env::args().skip(1);
    let first = match args.next() {
        Some(value) => value,
        None => {
            eprintln!("usage: rlpenc <hex[,hex...]>");
            std::process::exit(2);
        }
    };
    let mut parts = vec![first];
    parts.extend(args);
    let input = parts.join(",");
    match run(&input) {
        Ok(output) => println!("{output}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}

fn run(input: &str) -> Result<String, String> {
    let items = parse_items(input)?;
    let encoded = if items.len() == 1 {
        items[0].encode()
    } else {
        Item::List(items).encode()
    };
    Ok(to_hex(&encoded))
}
