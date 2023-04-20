use std::fmt;
use std::fmt::Formatter;
use std::io;
use std::io::Write;
use std::fmt::Write as FmtWrite;
use symbol::Symbol;
use crate::CmdReturn::{CmdFunc, CmdHelp, CmdNone};

// FactBase Definitions

struct Argument {
    name: Symbol,
    is_literal: bool,
}
impl Argument {
    fn new(name:Symbol, is_literal: bool) -> Argument {
        Self { name, is_literal}
    }
}
impl fmt::Display for Argument {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.is_literal {
            write!(f, "=").unwrap();
        }
        write!(f, "{}", self.name)
    }
}
struct Term {
    name: Symbol,
    is_negation: bool,
    arguments: Vec<Argument>,
}
impl Term {
    fn new(name: Symbol, is_negation: bool, arguments: Vec<Argument>) -> Term {
        Self { name, is_negation, arguments }
    }
}
impl fmt::Display for Term {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.is_negation {
            write!(f, "!").unwrap();
        }
        write!(f, "{}(", self.name).unwrap();
        for a in self.arguments.iter().take(1) {
            write!(f, "{}", a).unwrap();
        }
        for a in self.arguments.iter().skip(1) {
            write!(f, ", {}", a).unwrap();
        }
        write!(f, ")")
    }
}

struct Condition {
    term: Term,
    is_negation: bool,
    from_arg_map: Vec<u8>,
    to_arg_map: Vec<u8>,
    marge_map: Vec<u8>
}
// impl Condition {
//     fn is_negation(&self) -> bool{
//         self.is_negation
//     }
// }
struct Assertion {
    term: Term,
    is_negation: bool,
    to_arg_map: Vec<u8>
}
struct Function {
    term: Term,
    conditions: Vec<Condition>,
    assertions: Vec<Assertion>
}
impl Function {
    fn new(term:Term) -> Function {
        Self {term, conditions: vec![], assertions: vec![] }
    }
    // fn is_fact(&self) -> bool {
    //     self.conditions.len() == 0
    // }
    // fn is_inference(&self) -> bool {
    //     self.conditions.len() > 0
    // }
    // fn is_multi_inference(&self) -> bool {
    //     self.conditions.len() > 1
    // }
    // fn is_action(&self) -> bool {
    //     self.assertions.len() != 0
    // }
}
impl fmt::Display for Function {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.term).unwrap();
        if self.conditions.len() > 0 {
            write!(f, ":").unwrap();
            for c in self.conditions.iter().take(1) {
                write!(f, "{}", c.term).unwrap();
            }
            for c in self.conditions.iter().skip(1) {
                write!(f, ", {}", c.term).unwrap();
            }
        }
        if self.assertions.len() > 0 {
            write!(f, "/n    > ").unwrap();
            for a in self.assertions.iter().take(1) {
                write!(f, "{}", a.term).unwrap();
            }
            for a in self.assertions.iter().skip(1) {
                write!(f, ", {}", a.term).unwrap();
            }
        }
        write!(f, "")
    }
}
struct FunctionList {
    list: Vec<Function>
}
impl FunctionList {
    fn add(&mut self, function: Function) {
        self.list.push(function);
    }
}
impl fmt::Display for FunctionList {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for function in &self.list {
            write!(f, "{}\n", function).unwrap();
        }
        write!(f, "")
    }
}

struct FactBase {
    facts: FunctionList,
    inferences: FunctionList,
    actions: FunctionList
}
impl FactBase {
    fn new(facts: FunctionList, inferences: FunctionList, actions: FunctionList) -> FactBase {
        Self { facts, inferences, actions, }
    }
}
impl fmt::Display for FactBase {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.facts).unwrap();
        write!(f, "{}", self.inferences).unwrap();
        write!(f, "{}", self.actions)
    }
}


// // Fact definition
// struct Fact<'a> {
//     term: &'a Term,
//     values: Vec<Symbol>,
//     valid: u8
// }
// impl<'a> Fact<'a> {
//     fn new(term: &'a Term) -> Fact { Self {term, values: vec![], valid: 0 } }
//     fn add_values(&mut self, mut value_tuple: Vec<Symbol>) {
//         if self.term.arguments.len() != value_tuple.len() {
//             !panic!("Argument number mismatch.");
//         } else {
//             self.values.append(&mut value_tuple);
//         }
//     }
// }
// impl fmt::Display for Fact {
//     fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
//         write!(f, "{}(", self.term)
//     }
// }



const NAME: &str = "Zoelver";
const VERSION: &str = "v0.1";
const GREETING: &str = "An endearingly slow solver seeking to improve.";
const PROMPT: &str = ">";

// Testing
fn init(factbase: &mut FactBase) {
    let a1 = Argument::new("a1".into(), false);
    let b1 = Argument::new("b1".into(), false);
    let b2 = Argument::new("b2".into(), false);
    let b3 = Argument::new("b3".into(), false);
    let name = "corridor".into();
    let f1 = Function::new(Term::new(name, false, vec![a1, b1]));
    let b1 = Argument::new("b1".into(), false);
    let f2 = Function::new(Term::new(name, false, vec![b1, b2]));
    let b2 = Argument::new("b2".into(), false);
    let f3 = Function::new(Term::new(name, false, vec![b2, b3]));
    let t1 = Term::new("hero_at".into(), false, vec![Argument::new("a1".into(), false)]);
    factbase.facts.add(f1);
    factbase.facts.add(Function::new(t1));
    factbase.inferences.add(f2);
    factbase.actions.add(f3);
}

fn show_cmd(_cmd: Vec<&str>, factbase: &mut FactBase) {
    println!("Zoelver Factbase");
    println!("------------------------------");
    print!("{}", factbase);
}

fn load_cmd(cmd: Vec<&str>, _factbase: &mut FactBase) {
    print!("load command");
    for arg in &cmd[1..] {
        print!(" <{}>", arg);
    }
    println!();
}

enum CmdReturn {
    CmdNone,
    CmdHelp(String),
    CmdFunc(fn(Vec<&str>, &mut FactBase))
}

fn parse_command(cmd: &Vec<&str>) -> CmdReturn {
    // Table to hold commands, associated service functions and help text.
    struct Cmd {
        name: &'static str,
        desc: &'static str,
        func: fn(Vec<&str>, &mut FactBase),
        help: &'static str,
    }

    let cmd_table: Vec<Cmd> = vec![
        Cmd { name: "help",    desc: "h[elp]        ", func: show_cmd, help: "Help", }, // help_cmd called separately
        Cmd { name: "load",    desc: "l[oad]  <file>", func: load_cmd, help: "Load function base from <file>", },
        Cmd { name: "input",   desc: "i[nput] <file>", func: show_cmd, help: "Input commands from <file>", },
        Cmd { name: "show",    desc: "s[how]        ", func: show_cmd, help: "Show the function base", },
        Cmd { name: "dump",    desc: "d[ump]        ", func: show_cmd, help: "Dump the function base for debugging", },
        Cmd { name: "query",   desc: "? <term>      ", func: show_cmd, help: "Query a <term>", },
        Cmd { name: "solve",   desc: "$ <term>      ", func: show_cmd, help: "Show the function base", },
        Cmd { name: "stats",   desc: "st[ats]       ", func: show_cmd, help: "display solve statistics", },
        Cmd { name: "trace",   desc: "t[race]       ", func: show_cmd, help: "Toggle tracing level", },
        Cmd { name: "verbose", desc: "v[erbose]     ", func: show_cmd, help: "Toggle verbose mode", },
        Cmd { name: "syntax",  desc: "sy[ntax]      ", func: show_cmd, help: "Display fact base syntax", },
    ];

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
        .filter(|c| c.name.starts_with(cmd[0]))
        .next();
    match com {
        Some(c) if c.name == "help" => CmdHelp(format_help(cmd, &cmd_table)),
        Some(c) => CmdFunc(c.func),
        None => CmdNone
    }
}

fn main() {

    let facts = FunctionList{list:vec![]};
    let inferences = FunctionList{list:vec![]};
    let actions = FunctionList{list:vec![]};
    let mut factbase = FactBase::new(facts, inferences, actions);
    init(&mut factbase);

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

        match parse_command(&cmd) {
            CmdHelp(s) => println!("{}", s),
            CmdFunc(func) => func(cmd, &mut factbase),
            CmdNone => println!("Invalid Command. Try h for help."),
        }
        input_string.clear();
    }
}