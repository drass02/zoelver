// Zoelver main

use std::fs;
use std::io;
use std::io::Write;
use std::fmt::Write as FmtWrite;
use CmdReturn::{CmdFunc, CmdHelp, CmdInvalid, CmdNone};
use factbase::FactBase;
use parse::parse_factbase;

mod factbase;
mod parse;

const NAME: &str = "Zoelver";
const VERSION: &str = "v0.1";
const GREETING: &str = "An endearingly slow solver seeking to improve.";
const PROMPT: &str = ">";


pub struct Mode {
    verbose: bool,
    trace: u32,
    log: u32
}
impl Mode {
    fn new() -> Self { Self { verbose: false , trace: 0, log: 0 } }
}


fn read_file_arg(user_cmd: Vec<&str>, default: &str) -> Result<String, String> {
    let path = match user_cmd.get(1) {
        Some(s) => *s,
        None => default
    };
    if user_cmd.get(2).is_some() {
        return Err(String::from("Not expecting arg: <") + user_cmd[2] + ">")
    }
    let contents = fs::read_to_string(path);
    match contents {
        Ok(f) => Ok(f),
        Err(e) => Err(String::from("Unable to open file <") +
            path + ">: " + e.to_string().as_str())
    }
}


fn show_cmd(_user_cmd: Vec<&str>, factbase: &mut FactBase, _mode: &mut Mode) -> Result <(), String> {
    println!("Zoelver Factbase");
    println!("----------------");
    print!("{}", factbase);
    Ok(())
}


fn inpt_cmd(user_cmd: Vec<&str>, mut factbase: &mut FactBase, mode: &mut Mode) -> Result<(), String> {
    let contents = read_file_arg(user_cmd, "script")?;
    for (n, l) in contents.split("\n").enumerate() {
        if mode.verbose {
            println!("{}: {}", n, l);
        }
        let line: Vec<&str> = l.split_whitespace().collect();
        process_cmd(line, &mut factbase, mode)?;
    }
    Ok(())
}


fn load_cmd(user_cmd: Vec<&str>, factbase: &mut FactBase, mode: &mut Mode) -> Result <(), String> {
    let contents = read_file_arg(user_cmd, "config")?;
    match parse_factbase(contents, factbase, &mode) {
        Ok(_f) => println!("Factbase loaded ok."),
        Err(e) => return Err(e)
    };
    Ok(())
}


fn verb_cmd(_user_cmd: Vec<&str>, _factbase: &mut FactBase, mode: &mut Mode) -> Result <(), String>{
    mode.verbose = !mode.verbose;
    println!("Verbose = {}", mode.verbose);
    Ok(())
}


pub enum CmdReturn {
    CmdInvalid,
    CmdHelp(String),
    CmdFunc(fn(Vec<&str>, &mut FactBase, &mut Mode) -> Result <(), String>),
    CmdNone,
}

fn parse_command(user_cmd: &Vec<&str>) -> CmdReturn {
    struct Cmd {
        name: &'static str,
        desc: &'static str,
        func: fn(Vec<&str>, &mut FactBase, &mut Mode) -> Result<(), String>,
        help: &'static str,
    }
    let cmd_table: Vec<Cmd> = vec![
        Cmd { name: "help",    desc: "h[elp]        ", func: no_cmd,   help: "Help", }, // help trapped in match below, call format_help.
        Cmd { name: "load",    desc: "l[oad]  <file>", func: load_cmd, help: "Load fact base config from <file>", },
        Cmd { name: "input",   desc: "i[nput] <file>", func: inpt_cmd, help: "Input commands from <file>", },
        Cmd { name: "show",    desc: "s[how]        ", func: show_cmd, help: "Show the function base", },
        Cmd { name: "dump",    desc: "d[ump]        ", func: show_cmd, help: "Dump the function base for debugging", },
        Cmd { name: "query",   desc: "? <term>      ", func: show_cmd, help: "Query a <term>", },
        Cmd { name: "solve",   desc: "$ <term>      ", func: show_cmd, help: "Show the function base", },
        Cmd { name: "stats",   desc: "st[ats]       ", func: show_cmd, help: "display solve statistics", },
        Cmd { name: "trace",   desc: "t[race]       ", func: show_cmd, help: "Toggle tracing level", },
        Cmd { name: "verbose", desc: "v[erbose]     ", func: verb_cmd, help: "Toggle verbose mode", },
        Cmd { name: "syntax",  desc: "sy[ntax]      ", func: show_cmd, help: "Display config file syntax", },
        Cmd { name: "#",       desc: "#             ", func: no_cmd,   help: "Comment.", }, // comment trapped in match below, does nothing
    ];
    fn no_cmd(_a: Vec<&str>, _b: &mut FactBase, _c: &mut Mode) -> Result <(), String> { Ok(()) }

    fn format_help(cmd: &Vec<&str>, cmd_table: &Vec<Cmd>) -> String {
        let mut s = String::new();
        if cmd.len() > 1 {
            write!(s, "Unexpected argument <{}>.\n", cmd[1]).unwrap();
        }
        write!(s, "{} Help\n", NAME).unwrap();
        write!(s, "-----------------------------------------------------\n").unwrap();
        for com in cmd_table {
            write!(s, "{} - {}\n", com.desc, com.help).unwrap();
        }
        write!(s, "-----------------------------------------------------").unwrap();
        s
    }

    let com = cmd_table
        .iter()
        .filter(|c| c.name.starts_with(user_cmd[0]))
        .next();
    match com {
        Some(c) if c.name == "help" => CmdHelp(format_help(user_cmd, &cmd_table)),
        Some(c) if c.name == "#" => CmdNone,
        Some(c) => CmdFunc(c.func),
        None => CmdInvalid
    }
}


fn process_cmd(user_cmd: Vec<&str>, mut   factbase: &mut FactBase, mode: &mut Mode) -> Result<(), String> {
    if user_cmd.len() == 0 {
        return Ok(())
    }
    match parse_command(&user_cmd) {
        CmdHelp(s) => { println!("{}", s); Ok(()) },
        CmdFunc(func) => func(user_cmd, &mut factbase, mode),
        CmdInvalid => Err(String::from("Invalid Command. Try h for Help.")),
        CmdNone => Ok(())
    }
}


fn main() {

    println!("{} {} - {}", NAME, VERSION, GREETING);

    let mut factbase = FactBase::new();
    let mut mode = Mode::new();

    let mut input_string = String::new();
    loop {
        print!("{}", PROMPT);
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input_string)
            .expect("Failed to read line.");

        let user_cmd:Vec<&str> = input_string.split_whitespace().collect();
        if let Err (e) = process_cmd(user_cmd, &mut factbase, &mut mode) {
            println!("{}", e);
        }
        input_string.clear();
    }
}