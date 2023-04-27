// Zoelver main
// todo
// todo read command line argument and suppress all output except results. -i <script> -l <file> -v -$ <goal> -? <goal> -s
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
//    -- use capacity when allocating vecs to save on allocations.
//    -- use Symbol for arguments in facts, rather that is_literal.
//    -- for IW, determine novel based on new facts only
//    -- recompute inferences and actions for new facts only
//    -- remove duplicates from query results is expensive ... do it only when necessary ...
//    -- hash tables for factbase lookup
//    -- hash joins
//    -- multi-threading solve strategies
//    -- Early exit from inferences if affirmative condition with arguments required for the function is false
//    -- Early exit from inference if there are no affirmative values for negated conditions
//    -- decorator tag to replace inference with facts at load time. --> @ in the inference name


use std::{fs, io, process};
use std::io::Write;
use std::fmt::Write as FmtWrite;
use CmdReturn::{CmdFunc, CmdHelp, CmdInvalid, CmdNone};
use factbase::FactBase;
use crate::parse::{parse_string_to_factbase, parse_function};
use crate::query::{format_query_return, query};

mod factbase;
mod parse;
mod query;

const NAME: &str = "Zoelver";
const VERSION: &str = "v0.1";
const GREETING: &str = "An endearingly slow solver seeking to improve.";
const PROMPT: &str = ">";
const MAX_QUERY_LEVEL: u32 = 10;
const MAX_SOLVE_ITERATIONS: u32 = 0;


/// Mode: global settings
pub struct Mode {
    verbose: bool,
    // trace: u32,
    // log: u32
    query_facts: bool,          // include facts in query searches
    query_inferences: bool,     // include inferences in query searches
    query_actions: bool,        // include actions in query searches
    query_level: u32,           // current query level
    deepest_query: u32,         // deepest query executed
    max_query_level: u32,       // maximum allowed query depth
    _max_solve_iterations: u32   // maximum number of solver irterations
}
impl Mode {
    fn new() -> Self {
        Self { verbose: false,
            query_facts: true,
            query_inferences: true,
            query_actions: true,
            query_level: 0,
            deepest_query: 0,
            max_query_level: MAX_QUERY_LEVEL,
            _max_solve_iterations: MAX_SOLVE_ITERATIONS,
        }
    }
}


/// read_file_arg: read from file path or supplied default if none. Returns file contents as string.
fn read_file_arg(user_cmd: &str, default: &str) -> Result<String, String> {
    let user_cmd: Vec <&str> = user_cmd.split_whitespace().collect();
    let path = match user_cmd.get(0) {
        Some(s) => *s,
        None => default
    };
    let contents = fs::read_to_string(path);
    match contents {
        Ok(f) => Ok(f),
        Err(e) => Err(String::from("Unable to open file \"") +
            path + "\": " + e.to_string().as_str())
    }
}


/// show_cmd: display factbase
fn show_cmd(_user_cmd: &str, factbase_ref: &mut FactBase, _mode: &mut Mode) -> Result <(), String> {
    println!("Zoelver Factbase");
    println!("----------------");
    print!("{}", factbase_ref);
    Ok(())
}


/// dump_cmd: display factbase in debug format
fn dump_cmd(_user_cmd: &str, factbase_ref: &mut FactBase, _mode: &mut Mode) -> Result <(), String> {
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


/// input_cmd: read command input from script file path, or "script" by default.
fn input_cmd(user_cmd: &str, factbase_ref: &mut FactBase, mode: &mut Mode) -> Result<(), String> {
    let contents = read_file_arg(user_cmd, "script")?;
    for (n, line) in contents.split("\n").enumerate() {
        if mode.verbose {
            println!("{}: {}", n, line);
        }
        process_cmd(line, factbase_ref, mode)?;
    }
    Ok(())
}


/// synt_cmd: display factbase syntax.
fn syntax_cmd(_user_cmd: &str, _factbase: &mut FactBase, _mode: &mut Mode) -> Result <(), String> {
    println!("Zoelver Factbase Syntax");
    println!("------------------------------------------------------------------------");
    println!("<string>         -- alphanumeric characters and '_'");
    println!("<variable>       -- <string> (e.g. 'foo')");
    println!("<literal>        -- '='<string> (e.g., '=foo')");
    println!("<arg>            -- <literal> || <variable>");
    println!("<term>           -- <string>(<arg>, <arg>, ... )");
    println!("<name>           -- <string>(<var>, <var>, ... )");
    println!("<fact>           -- <name>");
    println!("<condition>      -- <term>, <term>, ...");
    println!("<assertion>      -- <name>");
    println!("<negation>       -- !<name>");
    println!("<inference>      -- <name>: <condition>");
    println!("<action>         -- <assertion> | <negation>");
    println!("<action_list>    -- <action>, <action>, ... ");
    println!("<function>       -- <fact> | <inference> | <inference> '>' <action_list>");
    println!("<factbase>       -- <function>, <function>, ...");
    println!("#                -- comment line");
    println!("------------------------------------------------------------------------");

    Ok(())
}


/// load_cmd: load factbase from config file path (or "config" by fault) into factbase_ref.
fn load_cmd(user_cmd: &str, factbase_ref: &mut FactBase, mode: &mut Mode) -> Result <(), String> {
    let contents = read_file_arg(user_cmd, "config")?;
    let fbase = match parse_string_to_factbase(contents, &mode) {
        Ok(f) => {println!("Factbase loaded ok."); f},
        Err(e) => return Err(e)
    };
    *factbase_ref = fbase;
    Ok(())
}


/// verb_cmd: toggle verbose mode.
fn verb_cmd(_user_cmd: &str, _factbase_ref: &mut FactBase, mode: &mut Mode) -> Result <(), String>{
    mode.verbose = !mode.verbose;
    println!("Verbose = {}", mode.verbose);
    Ok(())
}


/// exit_cmd: exit the program
fn exit_cmd(_user_cmd: &str, _factbase_ref: &mut FactBase, _mode: &mut Mode) -> Result <(), String>{
    process::exit(0);
}


/// query_cmd: execute query for specified term
fn query_cmd(user_cmd: &str, factbase_ref: &mut FactBase, mode: &mut Mode) -> Result <(), String> {
    let function: String = user_cmd.split_whitespace().collect();
    if function.len() == 0 {
        return Err(format!("Expecting <term>."))
    }
    let goal = parse_function(function)?;
    let qr = query(&goal, factbase_ref, mode)?;
    print!("{}", format_query_return(&goal, qr, mode));
    Ok(())
}


/// my_starts_with: variation on starts_with() trait. Returns true if <string> matches <pat> for the length of either.
fn my_starts_with(string: &str, pat: &str) -> bool {
    let prefix: Vec<&str>= pat.split_whitespace().collect();
    let i = string.chars().zip(prefix.get(0).unwrap().chars()).filter(|(a,b)| a == b).count();
    i == string.len() || i == prefix[0].len()
}

/// my_strip_prefix_substring: variation on strip_prefix() trait. Strips as many prefix characters from string as are present, returns the rest.
fn my_strip_prefix_substring<'a>(string: &'a str, prefix: &str) -> &'a str {
    let mut substring= string;
    for c in prefix.chars() {
        substring = match substring.strip_prefix(c) {
            None => {break}
            Some(subs) => subs
        };
    }
    substring
}


/// Command struct: contains command function to call for commands, help text, or invalid command.
pub enum CmdReturn<'a> {
    CmdInvalid,
    CmdHelp(String),
    CmdFunc(fn(&'a str, &mut FactBase, &mut Mode) -> Result <(), String>, &'a str),
    CmdNone,
}



/// parse_command: parse user input string. Returns command struct.
fn parse_command(user_cmd: &str) -> CmdReturn {
    struct Cmd {
        name: &'static str,
        desc: &'static str,
        func: fn(&str, &mut FactBase, &mut Mode) -> Result<(), String>,
        help: &'static str,
    }
    let cmd_table: Vec<Cmd> = vec![
        Cmd { name: "help",    desc: "h[elp]        ", func: no_cmd,    help: "Help", }, // help trapped in match below, call format_help.
        Cmd { name: "load",    desc: "l[oad]  <file>", func: load_cmd,  help: "Load fact base config from <file>", },
        Cmd { name: "input",   desc: "i[nput] <file>", func: input_cmd, help: "Input commands from <file>", },
        Cmd { name: "show",    desc: "s[how]        ", func: show_cmd,  help: "Show the function base", },
        Cmd { name: "dump",    desc: "d[ump]        ", func: dump_cmd,  help: "Dump the function base for debugging", },
        Cmd { name: "?",       desc: "?[uery] <term>", func: query_cmd, help: "Query a <term>", },
        Cmd { name: "$olve",   desc: "$[olve] <term>", func: show_cmd,  help: "Solve for <term>", },
        Cmd { name: "stats",   desc: "st[ats]       ", func: show_cmd,  help: "display solve statistics", },
        Cmd { name: "trace",   desc: "t[race]       ", func: show_cmd,  help: "Toggle tracing level", },
        Cmd { name: "verbose", desc: "v[erbose]     ", func: verb_cmd,  help: "Toggle verbose mode", },
        Cmd { name: "syntax",  desc: "sy[ntax]      ", func: syntax_cmd,help: "Display config file syntax", },
        Cmd { name: "exit",    desc: "e[xit]        ", func: exit_cmd,  help: "Exit the program", },
        Cmd { name: "#",       desc: "#             ", func: no_cmd,    help: "Comment.", }, // comment trapped in match below, does nothing
    ];

    fn no_cmd(_a: &str, _b: &mut FactBase, _c: &mut Mode) -> Result <(), String> { Ok(()) }

    fn format_help(cmd_table: &Vec<Cmd>) -> String {
        let mut help_string = String::new();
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
        .filter(|c| my_starts_with(c.name, user_cmd))
        .next();
    match com {
        Some(c) if c.name == "help" => CmdHelp(format_help(&cmd_table)),
        Some(c) if c.name == "#" => CmdNone,
        Some(c) => CmdFunc(c.func, my_strip_prefix_substring(user_cmd, c.name)),
        None => CmdInvalid
    }
}



fn process_cmd(user_cmd: &str, factbase_ref: &mut FactBase, mode: &mut Mode) -> Result<(), String> {
    let user_cmd = user_cmd.trim();
    if user_cmd.len() == 0 {    // ignore blank lines
        return Ok(())
    }
    match parse_command(user_cmd) {
        CmdHelp(s) => { println!("{}", s); Ok(()) },
        CmdFunc(func, remainder) => func(remainder, factbase_ref, mode),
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

        // let user_cmd:&str = input_string.split_whitespace().collect();
        match process_cmd(&input_string, &mut factbase, &mut mode) {
            Ok(_) => {}
            Err(e) => {println!("{}", e)}
        }
        input_string.clear();
    }
}