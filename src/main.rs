use std::io;
use std::io::Write;

const NAME: &str = "Zoelver";
const VERSION: &str = "v0.1";
const GREETING: &str = "An endearingly slow solver seeking to improve.";
const PROMPT: &str = ">";

fn main() {

    println!("{} {} - {}", NAME, VERSION, GREETING);

    let mut input_string = String::new();
    loop {
        print!("{}", PROMPT);
        io::stdout().flush().unwrap();
        io::stdin ()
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
        Cmd {name: "help",    desc: "h[elp]        ", func: show_cmd, help: "Help"}, // help_cmd called separately
        Cmd {name: "load",    desc: "l[oad]  <file>", func: load_cmd, help: "Load function base from <file>"},
        Cmd {name: "input",   desc: "i[nput] <file>", func: show_cmd, help: "Input commands from <file>"},
        Cmd {name: "show",    desc: "s[how]        ", func: show_cmd, help: "Show the function base"},
        Cmd {name: "dump",    desc: "d[ump]        ", func: show_cmd, help: "Dump the function base for debugging"},
        Cmd {name: "query",   desc: "? <term>      ", func: show_cmd, help: "Query a <term>"},
        Cmd {name: "solve",   desc: "$ <term>      ", func: show_cmd, help: "Show the function base"},
        Cmd {name: "stats",   desc: "st[ats]       ", func: show_cmd, help: "display solve statistics"},
        Cmd {name: "trace",   desc: "t[race]       ", func: show_cmd, help: "Toggle tracing level"},
        Cmd {name: "verbose", desc: "v[erbose]     ", func: show_cmd, help: "Toggle verbose mode"},
        Cmd {name: "syntax",  desc: "sy[ntax]      ", func: show_cmd, help: "Display function base syntax"},
    ];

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
    let com = cmd_table.iter().filter(|c| c.name.starts_with(cmd[0])).next();
    match com {
        Some(c) if c.name == "help" => help_cmd(cmd, &cmd_table),
        Some(c) => (c.func)(cmd),
        _ => println!("Invalid command. Try 'h' for help.")
    }

}