// use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::fmt;
use std::fmt::Formatter;
use std::io;
use std::io::Write;

// Function data structures

type Symbol = i32;
struct Bimap {
    by_idx: Vec<String>,
    by_key: HashMap<String, Symbol>,
}
impl Bimap {
    fn new() -> Self {
        Self { by_idx: Vec::new(), by_key: HashMap::new() }
    }
    fn add(&mut self, name: String) -> Symbol {
        *self.by_key.entry(name).or_insert_with_key(|key| {
            self.by_idx.push(key.clone());
            (self.by_idx.len() - 1) as Symbol
        })
    }
    fn get(&self, idx: Symbol) -> &String {
        &self.by_idx[idx.abs() as usize]
    }
}

fn to_strong(idx: Symbol) {
    
}

// Term Definition
struct Term {
    name: Symbol,
    arguments: Vec<Symbol>,
}

impl Term {
    fn new(name: Symbol, arguments: Vec<Symbol>) -> Term {
        Self { name, arguments }
    }
    // fn is_negation(&self) -> bool {
    //     self.name < 0
    // }
}
impl fmt::Display for Term {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}(", self.name).unwrap();
        for x in self.arguments.iter().take(1) {
            write!(f, "{}", x).unwrap();
        }
        for x in self.arguments.iter().skip(1) {
            write!(f, ", {}", x).unwrap();
        }
        write!(f, ")")
    }
}

// struct Fact {
//     term: Term,
//     values: Vec<Symbol>,
//     valid: u8
// }


fn test() {

    let mut symbols = Bimap::new();
    let tok = symbols.add(String::from("test"));
    println!("token: {}", tok);
    let tok = symbols.add(String::from("another"));
    println!("token: {}", tok);

    let t1 = Term::new(tok, vec![5, 6, 7, 8]);
    println!("{}", t1);
    println!("token {} = {}", t1.name, symbols.get(t1.name));
}

const NAME: &str = "Zoelver";
const VERSION: &str = "v0.1";
const GREETING: &str = "An endearingly slow solver seeking to improve.";
const PROMPT: &str = ">";

fn main() {
    test();

    println!("{} {} - {}", NAME, VERSION, GREETING);

    let mut input_string = String::new();
    loop {
        print!("{}", PROMPT);
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut input_string)
            .expect("Failed to read line.");

        let cmd: Vec<&str> = input_string.split_whitespace().collect();
        if cmd.len() == 0 {
            continue;
        }

        process_command(cmd);
        input_string.clear();
    }
}

fn show_cmd(cmd: Vec<&str>) {
    print!("show command");
    for arg in &cmd[1..] {
        print!(" <{}>", arg);
    }
    println!();
}

fn load_cmd(cmd: Vec<&str>) {
    print!("load command");
    for arg in &cmd[1..] {
        print!(" <{}>", arg);
    }
    println!();
}

fn process_command(cmd: Vec<&str>) {
    // Table to hold commands, associated service functions and help text.
    struct Cmd {
        name: &'static str,
        desc: &'static str,
        func: fn(Vec<&str>),
        help: &'static str,
    }

    let cmd_table: Vec<Cmd> = vec![
        Cmd { name: "help",    desc: "h[elp]        ", func: no_cmd, help: "Help", }, // help_cmd called separately
        Cmd { name: "load",    desc: "l[oad]  <file>", func: load_cmd, help: "Load function base from <file>", },
        Cmd { name: "input",   desc: "i[nput] <file>", func: show_cmd, help: "Input commands from <file>", },
        Cmd { name: "show",    desc: "s[how]        ", func: show_cmd, help: "Show the function base", },
        Cmd { name: "dump",    desc: "d[ump]        ", func: show_cmd, help: "Dump the function base for debugging", },
        Cmd { name: "query",   desc: "? <term>      ", func: show_cmd, help: "Query a <term>", },
        Cmd { name: "solve",   desc: "$ <term>      ", func: show_cmd, help: "Show the function base", },
        Cmd { name: "stats",   desc: "st[ats]       ", func: show_cmd, help: "display solve statistics", },
        Cmd { name: "trace",   desc: "t[race]       ", func: show_cmd, help: "Toggle tracing level", },
        Cmd { name: "verbose", desc: "v[erbose]     ", func: show_cmd, help: "Toggle verbose mode", },
        Cmd { name: "syntax",  desc: "sy[ntax]      ", func: show_cmd, help: "Display function base syntax", },
    ];

    fn no_cmd(_cmd: Vec<&str>) {}

    fn help_cmd(cmd: Vec<&str>, cmd_table: &Vec<Cmd>) {
        if cmd.len() > 1 {
            println!("Unexpected argument <{}>.", cmd[1]);
        }
        println!("{} Help", NAME);
        println!("-----------------------------------------------------");
        for com in cmd_table {
            println!("{} - {}", com.desc, com.help)
        }
        println!("-----------------------------------------------------");
    }

    // Main command processing loop
    let com = cmd_table
        .iter()
        .filter(|c| c.name.starts_with(cmd[0]))
        .next();
    match com {
        Some(c) if c.name == "help" => help_cmd(cmd, &cmd_table),
        Some(c) => (c.func)(cmd),
        None => println!("Invalid command. Try 'h' for help."),
    }
}
