// Zoelver main

// todo query command
// todo write some kind of test harness for query
// todo write command line interface
// todo expand invariant inferences
// todo refactor parse routines as try_from traits .. e.g. impl TryFrom<&str> for Function { fn try_from(val: &str) -> Result<Self, String> {Ok(Function), else Err(string).}
// todo write solve ... think about how solve strategies can be selected on the fly, maybe try on e after another.
// todo test with gripper problem in iCloud/slowver/image
// todo syntax command
// todo option keyword to expand false facts for given solve strategies --> @world <open> / <closed>
// todo Optimizations:
//    -- for IW, determine novel based on new facts only
//    -- recompute inferences and actions for new facts only
//    -- remove duplicates from query results is expensive ... do it only when necessary ...
//    -- hash tables for factbase lookup
//    -- hash joins
//    -- multi-threading solve strategies
//    -- Early exit from inferences if affirmative condition with arguments required for the function is false
//    -- Early exit from inference if there are no affirmative values for negated conditions
//    -- decorator tag to replace inference with facts at load time. --> @ in the inference name


use std::{env, fs};
use std::io;
use std::io::Write;
use std::fmt::Write as FmtWrite;
use CmdReturn::{CmdFunc, CmdHelp, CmdInvalid, CmdNone};
use factbase::FactBase;
use crate::parse::parse_string_to_factbase;

mod factbase;
mod parse;

const NAME: &str = "Zoelver";
const VERSION: &str = "v0.1";
const GREETING: &str = "An endearingly slow solver seeking to improve.";
const PROMPT: &str = ">";


/// Mode: global settings for operation
pub struct Mode {
    verbose: bool,
    // trace: u32,
    // log: u32
}
impl Mode {
    fn new() -> Self { Self { verbose: false} }
}


/// read_file_arg: read from file path or supplied default if none. Returns file contents as string.
fn read_file_arg(user_cmd: Vec<&str>, default: &str) -> Result<String, String> {
    let path = match user_cmd.get(1) {
        Some(s) => *s,
        None => default
    };
    if user_cmd.get(2).is_some() {
        return Err(String::from("Not expecting: \"") + user_cmd[2] + "\"")
    }
    let contents = fs::read_to_string(path);
    match contents {
        Ok(f) => Ok(f),
        Err(e) => Err(String::from("Unable to open file \"") +
            path + "\": " + e.to_string().as_str())
    }
}

/// show_cmd: display factbase
fn show_cmd(_user_cmd: Vec<&str>, factbase_ref: &mut FactBase, _mode: &mut Mode) -> Result <(), String> {
    println!("Zoelver Factbase");
    println!("----------------");
    print!("{}", factbase_ref);
    Ok(())
}

/// dump_cmd: display factbase in debug format
fn dump_cmd(_user_cmd: Vec<&str>, factbase_ref: &mut FactBase, _mode: &mut Mode) -> Result <(), String> {
    println!("Zoelver Factbase");
    println!("----------------");
    for inference in &factbase_ref.inferences.list {
        println!("{}:", inference.term);
        for condition in &inference.conditions {
            println!("    {}", condition.term);
            println!("    --> From:  {:?}", condition.from_arg_map);
            println!("    --> To:    {:?}", condition.to_arg_map);
            println!("    --> Merge: {:?}", condition.merge_map)
        }
    }
    for action in &factbase_ref.actions.list {
        println!("{} ", action.term);
        for condition in &action.conditions {
            println!("    : {}", condition.term);
            println!("    --> From: {:?}", condition.from_arg_map);
            println!("    --> To:   {:?}", condition.to_arg_map);
            println!("    --> Merge: {:?}", condition.merge_map)
        }
        for assertion in &action.assertions {
            println!("    > {}", assertion.term);
            println!("    --> To:   {:?}", assertion.to_arg_map);
        }
    }
    Ok(())
}

/// inpt_cmd: read command input from script file path, or "script" by default.
fn inpt_cmd(user_cmd: Vec<&str>, factbase_ref: &mut FactBase, mode: &mut Mode) -> Result<(), String> {
    let contents = read_file_arg(user_cmd, "script")?;
    for (n, l) in contents.split("\n").enumerate() {
        if mode.verbose {
            println!("{}: {}", n, l);
        }
        let line: Vec<&str> = l.split_whitespace().collect();
        process_cmd(line, factbase_ref, mode)?;
    }
    Ok(())
}

/// synt_cmd: display factbase syntax.
fn synt_cmd(_user_cmd: Vec<&str>, _factbase: &mut FactBase, _mode: &mut Mode) -> Result <(), String> {
    println!("Zoelver Factbase Syntax");
    println!();
    Ok(())
}

/// load_cmd: load factbase from config file path (or "config" by fault) into factbase_ref.
fn load_cmd(user_cmd: Vec<&str>, factbase_ref: &mut FactBase, mode: &mut Mode) -> Result <(), String> {
    let contents = read_file_arg(user_cmd, "config")?;
    let fbase = match parse_string_to_factbase(contents, &mode) {
        Ok(f) => {println!("Factbase loaded ok."); f},
        Err(e) => return Err(e)
    };
    *factbase_ref = fbase;
    Ok(())
}

/// verb_cnd: toggle verbose mode.
fn verb_cmd(_user_cmd: Vec<&str>, _factbase_ref: &mut FactBase, mode: &mut Mode) -> Result <(), String>{
    mode.verbose = !mode.verbose;
    println!("Verbose = {}", mode.verbose);
    Ok(())
}

/// Command struct: contains command function to call for commands, help text, or invalid command.
pub enum CmdReturn {
    CmdInvalid,
    CmdHelp(String),
    CmdFunc(fn(Vec<&str>, &mut FactBase, &mut Mode) -> Result <(), String>),
    CmdNone,
}

/// parse_command: parse user input string. Returns command struct.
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
        Cmd { name: "dump",    desc: "d[ump]        ", func: dump_cmd, help: "Dump the function base for debugging", },
        Cmd { name: "query",   desc: "? <term>      ", func: show_cmd, help: "Query a <term>", },
        Cmd { name: "solve",   desc: "$ <term>      ", func: show_cmd, help: "Show the function base", },
        Cmd { name: "stats",   desc: "st[ats]       ", func: show_cmd, help: "display solve statistics", },
        Cmd { name: "trace",   desc: "t[race]       ", func: show_cmd, help: "Toggle tracing level", },
        Cmd { name: "verbose", desc: "v[erbose]     ", func: verb_cmd, help: "Toggle verbose mode", },
        Cmd { name: "syntax",  desc: "sy[ntax]      ", func: synt_cmd, help: "Display config file syntax", },
        Cmd { name: "#",       desc: "#             ", func: no_cmd,   help: "Comment.", }, // comment trapped in match below, does nothing
    ];

    fn no_cmd(_a: Vec<&str>, _b: &mut FactBase, _c: &mut Mode) -> Result <(), String> { Ok(()) }

    fn format_help(cmd: &Vec<&str>, cmd_table: &Vec<Cmd>) -> String {
        let mut help_string = String::new();
        if cmd.len() > 1 {
            write!(help_string, "Unexpected argument <{}>.\n", cmd[1]).unwrap();
        }
        write!(help_string, "{} Help\n", NAME).unwrap();
        write!(help_string, "-----------------------------------------------------\n").unwrap();
        for com in cmd_table {
            write!(help_string, "{} - {}\n", com.desc, com.help).unwrap();
        }
        write!(help_string, "-----------------------------------------------------").unwrap();
        help_string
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


fn process_cmd(user_cmd: Vec<&str>, factbase_ref: &mut FactBase, mode: &mut Mode) -> Result<(), String> {
    if user_cmd.len() == 0 {
        return Ok(())
    }
    match parse_command(&user_cmd) {
        CmdHelp(s) => { println!("{}", s); Ok(()) },
        CmdFunc(func) => func(user_cmd, factbase_ref, mode),
        CmdInvalid => Err(String::from("Invalid Command. Try h for Help.")),
        CmdNone => Ok(())
    }
}

/// CLI main function
fn main() {

    println!("{} {} - {}", NAME, VERSION, GREETING);

    // initialize static values
    let mut factbase = FactBase::new();
    let mut mode = Mode::new();

    // Main command loop ...
    let mut input_string = String::new();
    loop {
        print!("{}", PROMPT);
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input_string)
            .expect("Failed to read line.");

        let user_cmd:Vec<&str> = input_string.split_whitespace().collect();
        match process_cmd(user_cmd, &mut factbase, &mut mode) {
            Ok(_) => {}
            Err(e) => {println!("{}", e)}
        }
        input_string.clear();
    }
}