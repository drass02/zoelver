// parse module

use crate::Mode;

pub fn load_file(contents: String, mode: &Mode) -> Result <(), String> {
    for (n, l) in contents.split("\n").enumerate() {
        if mode.verbose {
            println!("{}: {}", n, l);
        }
        let line = l.split_whitespace().collect();
        parse_function(n, line)?
    }
    Ok(())
}

fn parse_function(_n: usize, _line: String) -> Result<(), String> {
Ok(())
}