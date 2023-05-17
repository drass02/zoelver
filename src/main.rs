// Zoelver main
// added: negnorm command to negative_normalize factbase for debugging.
// added: relax command for debugging.
// fixed: altered functions in negation_normalize() and relax() are now function.normalized().
// fixed: negation_normalize() now does not add negated fact variants for facts that are in the factbase.
// fixed: stopped using PartialEq in .retain() closure in apply_asserts()
// fixed: reinstated filter on deduping only when necessary.
/// todo
//      % create a 'results' dictionary with results for all conditions except 'facts_only' results.
//      % when evaluating, we first look to see if there are values for any flagged conditions, and if so, we use them rather than evaluating.
//      % if we assert a fact with the same header as a condition, we have to trash the values in the results hash table.
//      % we copy this has table from node to node.
// todo Potential Optimizations:
//      -- eliminate/reduce clone of func.term onto 'changes' in apply_assets.
//      -- merge_results() = 10% try hash join
//      -- find() - 10%. Try hash tables for factbase lookup --> tradeoff makes adding facts more expensive which will slow down solve.
//      -- remove clones in IW
//      -- decorator tag to replace inference with facts at load time. --> @ in the inference name
//      -- recompute inferences and actions for new facts only ...
//      -- multi-threading solve strategies
//      -- reversing inferences [ie. cor(from, to) = cor(to, from)] generate the same list of facts twice. optimize!
//      -- solve mode never passes literals to conditions so there is no need for bind_goal_values_to. remove it in solve_mode.
//      -- no use of literals in solve so no need to filter results in bind_goal_values_from.
//      -- we dont' use literals in solve mode so we can dispense with the comparisons when evaluating facts and inferences.
//      -- negative normalize before IW so that we don't have to do the quirks with negative facts
// todo select whether the goal query should be tested on node creation or selection.
// todo test with gripper problem in iCloud/slowver/image
// todo prevent literals in facts and assertions ?
// Demoted items:
//      -- eliminate/reduce clone of fact_list in apply_asserts. --> experiment with fixed length arg_array. No lock.
//      -- Early exit from inference if there are no affirmative values for negated conditions
//              Doesn't happen very often, and no affirmative values means remaining joins will be very fast.
//      -- Early exit from inferences if affirmative condition with arguments required for the function is false
//              Not likely to generate significant savings. We still need all the results values for assertions.
//      -- hash joins: trade off it not clear since average join size is very small

//      -- make a master list of functions and refer to them by index only. Therefore we'll have much smaller data structures.
//              not worth it just for memory savings


use std::{env, fmt, fs, io, process};
use std::io::Write;
use std::fmt::{Formatter, Write as FmtWrite};
use std::time::{Duration};
use factbase::FactBase;
use crate::Com::{Basic, Input, SetMode, Query, Standard, Display, Xform, QR, Assert};
use crate::parse::{parse_string_to_factbase, parse_function};
use crate::query::{query, QueryResult, QueryReturn};
use crate::solve::{solve};

mod factbase;
mod parse;
mod query;
mod solve;
mod symbol;
mod novelty;
mod heuristics;

const NAME: &str = "Zoelver";
const VERSION: Option<&str> = option_env!("CARGO_PKG_VERSION");
const GREETING: &str = "An endearingly slow solver seeking to improve.";
const PROMPT: &str = ">";
const MAX_QUERY_LEVEL: u32 = 10;
const MAX_SOLVE_ITERATIONS: u32 = 500_000;

#[derive(Copy, Clone)]
enum HeuristicType{
    HAdd,
    HMax
}

#[derive(Copy, Clone)]
enum SolveStrategy {
    BFS,
    IW,
    H(HeuristicType),
}
impl fmt::Display for SolveStrategy {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            SolveStrategy::BFS => { write!(f, "bfs") }
            SolveStrategy::IW => { write!(f, "iw") }
            SolveStrategy::H(HeuristicType::HAdd) => write!(f, "hadd"),
            SolveStrategy::H(HeuristicType::HMax) => write!(f, "hmax")
        }
    }
}

#[derive(Clone, Copy)]
/// Mode: global settings
pub struct Mode {
    verbose: bool,
    // trace: u32,
    // log: u32
    query_facts: bool,          // include facts in query searches
    query_inferences: bool,     // include inferences in query searches
    query_actions: bool,
    query_level: u32,           // current query level
    deepest_query: u32,         // deepest query executed
    max_query_level: u32,       // maximum allowed query depth
    solve_strategy: SolveStrategy,
    capacity_new_nodes: usize,
    capacity_used_nodes: usize,
    capacity_iw_atoms:usize,
    capacity_iw_pairs:usize,
    max_solve_iterations: u32,  // maximum number of solver iterations
    solve_iterations:u32,
    stats_nodes_created:u32,
    stats_nodes_pruned:u32,
    stats_nodes_expanded:u32,
    stats_inferences_processed:u32,
    stats_merges_performed:u32,
    stats_tuples_compared:u32,
    stats_avg_join_size:f32,
    stats_solve_time: Duration,
}
impl Mode {
    fn new() -> Self {
        Self {
            verbose: false,
            query_facts: true,
            query_inferences: true,
            query_actions: false,
            query_level: 0,
            deepest_query: 0,
            max_query_level: MAX_QUERY_LEVEL,
            solve_strategy: SolveStrategy::IW,
            capacity_new_nodes: 10,
            capacity_used_nodes: 50,
            capacity_iw_atoms: 1000,
            capacity_iw_pairs: 20000,
            max_solve_iterations: MAX_SOLVE_ITERATIONS,
            solve_iterations: 0,
            stats_nodes_created: 0,
            stats_nodes_pruned: 0,
            stats_nodes_expanded: 0,
            stats_inferences_processed: 0,
            stats_merges_performed: 0,
            stats_tuples_compared: 0,
            stats_avg_join_size: 0.0,
            stats_solve_time: Duration::new(0, 0)
        }
    }
    fn reset_stats(&mut self) {
        self.solve_iterations = 0;
        self.stats_nodes_created = 0;
        self.stats_nodes_pruned =  0;
        self.stats_nodes_expanded =  0;
        self.stats_inferences_processed = 0;
        self.stats_merges_performed = 0;
        self.stats_tuples_compared = 0;
        self.stats_avg_join_size = 0.0;
        self.stats_solve_time = Duration::ZERO;
    }
    fn add_stats(&mut self, other: Mode) {
        self.solve_iterations += other.solve_iterations;
        self.stats_nodes_created += other.stats_nodes_created;
        self.stats_nodes_pruned += other.stats_nodes_pruned;
        self.stats_nodes_expanded += other.stats_nodes_expanded;
        self.stats_inferences_processed += other.stats_inferences_processed;
        self.stats_merges_performed += other.stats_merges_performed;
        self.stats_tuples_compared += other.stats_tuples_compared;
        self.stats_avg_join_size = (self.stats_avg_join_size + other.stats_avg_join_size)/2.0;
        if other.deepest_query > self.deepest_query {
            self.deepest_query = other.deepest_query;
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

// command processors -------------------------

/// show_cmd: display factbase
fn show_cmd(factbase_ref: &FactBase) {
    println!("Zoelver Factbase");
    println!("----------------");
    print!("{}", factbase_ref);
}


/// xform_cmd: display factbase
fn negnorm_cmd(factbase: &mut FactBase) -> Result <(), String> {
    factbase.negation_normalize()?;
    println!("Factbase transformation complete.");
    Ok(())
}


/// xform_cmd: display factbase
fn relax_cmd(factbase: &mut FactBase) -> Result <(), String> {
    factbase.relax()?;
    println!("Factbase transformation complete.");
    Ok(())
}


/// dump_cmd: display factbase in debug format
fn dump_cmd(factbase_ref: &FactBase) {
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
}

/// input_cmd: read command input from test_query_script.txt file path, or "script.txt" by default.
fn input_cmd(user_cmd: &str, factbase_ref: &mut FactBase, mode: &mut Mode, last: &mut QueryReturn) -> Result<(), String> {
    let contents = read_file_arg(user_cmd, "script.txt")?;
    for (n, line) in contents.split("\n").enumerate() {
        if mode.verbose {
            println!("{}: {}", n+1, line);
        }
        match process_cmd(line, factbase_ref, mode, last) {
            Ok(val) => {
                if let Some(qr) = val {
                    *last = qr
                }
            }
            Err(e) => { return Err(e);}
        }
    }
    Ok(())
}

/// load_cmd: load factbase from config file path (or "config" by fault).
fn load_cmd(user_cmd: &str, factbase: &mut FactBase, mode: &mut Mode) -> Result <(), String> {
    let contents = read_file_arg(user_cmd, "config")?;
    let fbase = match parse_string_to_factbase(contents, &mode) {
        Ok(f) => {println!("Factbase loaded ok."); f},
        Err(e) => return Err(e)
    };
    *factbase = fbase;
    Ok(())
}


/// max_cmd: set the maximum number of solve iterations.
fn max_cmd(user_cmd: &str, _factbase_ref: &mut FactBase, mode: &mut Mode) -> Result <(), String> {
    let input = user_cmd.trim();
    let r = input.parse::<u32>();
    match r {
        Ok(max) =>  mode.max_solve_iterations = max,
        Err(_) => { }
    }
    println!("Max solve iterations = {}", mode.max_solve_iterations);
    Ok(())
}

fn cap_cmd(user_cmd: &str, _factbase_ref: &mut FactBase, mode: &mut Mode) -> Result <(), String> {
    let input = user_cmd.trim();
    let args: Vec<&str> = input.split(',').collect();
    // for x in args {
    //     println!("\"{}\"", x);
    // }
    if let Some(val) = args.get(0) {
        if val.len() > 0 {
            match val.trim().parse::<usize>() {
                Ok(v) => { mode.capacity_new_nodes = v }
                Err(_) => { return Err(format!("Expecting unsigned integer for <new nodes> in {}", val)) }
            }
        }
    }
    if let Some(val) = args.get(1) {
        match val.trim().parse::<usize>() {
            Ok(v) => { mode.capacity_used_nodes = v }
            Err(_) => {return Err(format!("Expecting unsigned integer for <used nodes> in {}", val)) }
        }
    }
    if let Some(val) = args.get(2) {
        match val.trim().parse::<usize>() {
            Ok(v) => { mode.capacity_iw_atoms = v }
            Err(_) => {return Err(format!("Expecting unsigned integer for <iw atoms> in {}", val)) }
        }
    }
    if let Some(val) = args.get(3) {
        match val.trim().parse::<usize>() {
            Ok(v) => { mode.capacity_iw_pairs = v }
            Err(_) => {return Err(format!("Expecting unsigned integer for <iw pairs> in {}", val)) }
        }
    }
    println!("Capacity new nodes  = {}", mode.capacity_new_nodes);
    println!("Capacity used nodes = {}", mode.capacity_used_nodes);
    println!("Capacity iw atoms   = {}", mode.capacity_iw_atoms);
    println!("Capacity iw pairs   = {}", mode.capacity_iw_pairs);
    Ok(())
}

/// verb_cmd: toggle verbose mode.
fn verb_cmd(user_cmd: &str, mode: &mut Mode) {
    let input = user_cmd.trim();
    if input == "on" {
        mode.verbose = true
    } else if input == "off" {
        mode.verbose = false
    } else {
        mode.verbose = !mode.verbose;
    }
    println!("Verbose = {}", mode.verbose);
}

/// exit_cmd: exit the program
fn exit_cmd() {
    process::exit(0);
}

/// query_cmd: execute query for specified term
fn query_cmd(user_cmd: &str, factbase: &mut FactBase, mode: &mut Mode) -> QueryResult {
    let function: String = user_cmd.split_whitespace().collect();
    if function.len() == 0 {
        return Err(format!("Expecting <term>."))
    }
    let goal = parse_function(function)?;
    if goal.is_inference() {
        return Err(format!("Query target must be a <term>."))
    }
    mode.reset_stats();
    mode.query_actions = true;
    let qr = query(&goal, &factbase.facts, &factbase.inferences, &factbase.actions, mode)?;
    if mode.verbose {
        print!("{} = {}", goal, qr);
    } else {
        println!("{} = {}", goal, qr.status)
    }
    Ok(qr)
}


/// solve_cmd: solve for term
fn solve_cmd(user_cmd: &str, factbase: &mut FactBase, mode: &mut Mode) -> QueryResult {
    let function: String = user_cmd.split_whitespace().collect();
    if function.len() == 0 {
        return Err(format!("Expecting <term>."))
    }
    let goal = parse_function(function)?;
    if goal.is_inference() {
        return Err(format!("Query target must be a <term>."))
    }
    mode.reset_stats();
    let sr = solve(&goal, factbase, mode)?;
    print!("{} = {}", goal, sr.qr);
    println!("Solution:");
    for (id, term) in sr.history {
        println!("[{}] {}", id, term);
    }
    Ok(sr.qr)
}

/// result_cmd: display the last query result in string form
/// "status:arg,arg,arg:arg,arg,arg: ...
fn result_cmd(qr: &QueryReturn) {
    println!("{}", qr.to_string());
}


/// assert_cmd: assert the expected result for last query in string form
fn assert_cmd(user_cmd: &str, last: &QueryReturn) -> Result <(), String> {
    let input = user_cmd.trim();
    let data = QueryReturn::from(input);
    if data != *last {
        Err(format!("Assert failed: \n{} != \n{}", data, last))
    } else {
        Ok(())
    }
}


/// stats_cmd: display run stats.
fn stats_cmd(_user_cmd: &str, mode: &mut Mode) {
    let nc = mode.stats_nodes_created;
    println!("----------------------------------");
    println!("Solve Strategy        = {}",     mode.solve_strategy);
    println!("Solve Time            = {:?}ms", mode.stats_solve_time.as_millis());
    println!("Solve Iterations      = {}",     mode.solve_iterations);
    println!("Nodes Created         = {}",     mode.stats_nodes_created);
    if nc > 0 {
        println!("Per Node              = {}ms", (mode.stats_solve_time.as_millis() as f32 /
                                                            mode.stats_nodes_created as f32 * 1000.0).round() / 1000.0);
        println!("Nodes Pruned          = {}%", mode.stats_nodes_pruned * 100 / mode.stats_nodes_created);
        println!("Nodes Expanded        = {}%", mode.stats_nodes_expanded * 100 / mode.stats_nodes_created);
    } else {
        println!("Per Node              = {}ms", 0);
        println!("Nodes Pruned          = {}%", 0);
        println!("Nodes Expanded        = {}%", 0);
    }
    println!("Inferences Processed  = {}",     mode.stats_inferences_processed);
    println!("Merges performed      = {}",     mode.stats_merges_performed);
    println!("Tuples compared       = {}",     mode.stats_tuples_compared);
    println!("Avg. Join Size        = {}",     mode.stats_avg_join_size);
    println!("Deepest Query         = {}",     mode.deepest_query);
    println!("----------------------------------");
}


/// stats_cmd: display run stats.
fn strat_cmd(user_cmd: &str, mode: &mut Mode) {
    let input = user_cmd.trim();
    if input == "iw" {
        mode.solve_strategy = SolveStrategy::IW;
    } else if input == "bfs" {
        mode.solve_strategy = SolveStrategy::BFS;
    } else if input == "" {
        //
    } else {
        println!("Invalid strategy.")
    }
    println!("Strategy = {}", mode.solve_strategy);
}


/// syntax_cmd: display factbase syntax for documentation.
fn syntax_cmd() {

    let s =
        "Zoelver Factbase Syntax
 -----------------------------------------------------
 <string>         -- alphanumeric characters and '_'
 <variable>       -- <string> (e.g. 'var')
 <literal>        -- '='<string> (e.g., '=foo')
 <arg>            -- <literal> | <variable>
 <term>           -- <string>() | <string>(<arg>, <arg>, ... )
 <condition>      -- <term>, <term>, ...
 <entity>         -- <term>
 <fact>           -- <term>
 <inference>      -- <term>: <condition>
 <assertion>      -- <term> | !<term>, ...
 <action>         -- <term>: <condition> > <assertion>
 <function>       -- <entity> | <fact> | <inference> | <action>
 <factbase>       -- <function>, <function>, ...
 # | %            -- comment line
 -----------------------------------------------------
 Note: <literals> may only be used in <conditions>";

    println!("{}", s);
}

/// Command enum and struct: defines command processor functions.
pub enum Com<'a> {
    Basic(fn()),
    Display(fn(&FactBase)),
    Xform(fn(&mut FactBase) -> Result <(), String>),
    Standard(fn(&'a str, &mut FactBase, &mut Mode) -> Result <(), String>),
    SetMode(fn(&'a str, &mut Mode)),
    Input(fn(&'a str, &mut FactBase, &mut Mode, &mut QueryReturn) -> Result <(), String>),
    Query(fn(&'a str, &mut FactBase, &mut Mode) -> QueryResult),
    QR(fn(&QueryReturn)),
    Assert(fn(&str, &QueryReturn) -> Result <(), String>),
}
struct Cmd <'a>{
    name: &'a str,
    desc: &'a str,
    func: Com<'a>,
    help: &'a str,
}

/// process_cmd: parses user input and processes command. Returns any errors, and optionally a QueryReturn where apropriate.
fn process_cmd(user_cmd: &str, factbase: &mut FactBase, mode: &mut Mode, last: &mut QueryReturn) -> Result<Option<QueryReturn>, String> {

    // Command table
    let cmd_table: Vec<Cmd> = vec![
        Cmd { name: "help",    desc: "h[elp]          ", func: Basic(no_cmd),      help: "Help", },
        Cmd { name: "load",    desc: "l[oad]    <file>", func: Standard(load_cmd), help: "Load fact base config from <file>", },
        Cmd { name: "negnorm", desc: "n[egnorm]       ", func: Xform(negnorm_cmd), help: "Negation normalize factbase.", },
        Cmd { name: "relax",   desc: "r[elax]         ", func: Xform(relax_cmd),   help: "Generate \"relaxed\" version of the factbase.", },
        Cmd { name: "show",    desc: "s[how]          ", func: Display(show_cmd),  help: "Show the fact base", },
        Cmd { name: "dump",    desc: "d[ump]          ", func: Display(dump_cmd),  help: "Dump the fact base for debugging", },
        Cmd { name: "input",   desc: "i[nput]   <file>", func: Input(input_cmd),   help: "Input commands from <file>", },
        Cmd { name: "?",       desc: "?[uery]   <term>", func: Query(query_cmd),   help: "Query a <term>", },
        Cmd { name: "$",       desc: "$[olve]   <term>", func: Query(solve_cmd),   help: "Solve for <term>", },
        Cmd { name: "assert",  desc: "a[ssert]  <data>", func: Assert(assert_cmd), help: "Assert the expected query result <data>", },
        Cmd { name: "result",  desc: "r[esult]        ", func: QR(result_cmd),     help: "Display the last query result <data>", },
        Cmd { name: "stats",   desc: "st[ats]         ", func: SetMode(stats_cmd), help: "display solve statistics", },
        Cmd { name: "trace",   desc: "t[race]         ", func: Basic(no_cmd),      help: "Toggle tracing level", },
        Cmd { name: "maximum", desc: "m[aximum] <val> ", func: Standard(max_cmd),  help: "Set max number of solve iterations", },
        Cmd { name: "capacity",desc: "c[apacity]<vals>", func: Standard(cap_cmd),  help: "Set capacity: nodes new, nodes used, iw atoms, iw pairs", },
        Cmd { name: "strat",   desc: "s[trategy]<name>", func: SetMode(strat_cmd), help: "Set solve strategy: \"bfs\", \"iw\", \"diw\"", },
        Cmd { name: "verbose", desc: "v[erbose] on/off", func: SetMode(verb_cmd),  help: "Toggle verbose mode, or set \"on\" or \"off\"", },
        Cmd { name: "syntax",  desc: "sy[ntax]        ", func: Basic(syntax_cmd),  help: "Display config file syntax", },
        Cmd { name: "exit",    desc: "e[xit]          ", func: Basic(exit_cmd),    help: "Exit the program", },
        Cmd { name: "#",       desc: "#               ", func: Basic(no_cmd),      help: "Comment.", },

    ];
    // Helper functions
    /// my_starts_with: variation on starts_with() trait. Returns true if <string> matches <pat> for the length of either.
    fn my_starts_with(string: &str, pat: &str) -> bool {
        let prefix: Vec<&str>= pat.split_whitespace().collect();
        let i = string.chars()
            .zip(prefix.get(0).unwrap().chars()).filter(|(a,b)| a == b).count();
        i == string.len() || i == prefix[0].len()
    }
    /// my_strip_prefix: variation on strip_prefix() trait. Strips as many prefix characters from string as are present,
    /// returns the rest.
    fn my_strip_prefix<'a>(string: &'a str, prefix: &'a str) -> &'a str {
        let mut substring= string;
        for c in prefix.chars() {
            substring = match substring.strip_prefix(c) {
                None => {break}
                Some(subs) => subs
            };
        }
        substring
    }

    // stub for no command
    fn no_cmd() { }

    /// format_help: returns a help string derived from the command table.
    fn format_help(cmd_table: Vec<Cmd>) -> String {
        let mut help_string = String::new();
        write!(help_string, "{} Help\n", NAME).unwrap();

        write!(help_string, "------------------------------------------------------\n").unwrap();
        for com in cmd_table {
            write!(help_string, "{} - {}\n", com.desc, com.help).unwrap();
        }
        write!(help_string, "------------------------------------------------------").unwrap();
        help_string
    }

    // Process command mainline
    let user_cmd = user_cmd.trim();
    if user_cmd.len() == 0 {                    // ignore blank lines
        return Ok(None)
    }
    let com = cmd_table
        .iter()
        .filter(|c| my_starts_with(c.name, user_cmd))
        .next();
    match com {
        Some(c) if c.name == "help"   => {println!("{}", format_help(cmd_table)); Ok(None)},
        Some(c) => match c.func {
            Basic(func)        => { func(); Ok(None) }
            SetMode(func)  => {
                let user_cmd = my_strip_prefix(user_cmd, c.name);
                func(user_cmd, mode); Ok(None) }
            Display(func) => { func(factbase); Ok(None) }
            Xform(func) => { func(factbase)?; Ok(None) }
            Standard(func)   => {
                let user_cmd = my_strip_prefix(user_cmd, c.name);
                func(user_cmd, factbase, mode)?;
                Ok(None)
            }
            Input(func)   => {
                let user_cmd = my_strip_prefix(user_cmd, c.name);
                func(user_cmd, factbase, mode, last)?;
                Ok(None)
            }
            Query(func)   => {
                let user_cmd = my_strip_prefix(user_cmd, c.name);
                let qr = func(user_cmd, factbase, mode)?;
                Ok(Some(qr))
            }
            QR(func) => { func(last); Ok(None) }
            Assert(func) => {
                let user_cmd = my_strip_prefix(user_cmd, c.name);
                func(user_cmd, last)?;
                Ok(None)
            }
        },
        None    => Err(format!("Invalid command. Try Help."))
    }
}

/// CLI main function
fn main() {

    println!("{} {} - {}", NAME, VERSION.unwrap_or("unknown"), GREETING);

    // initialize static values
    let mut factbase = FactBase::new();
    let mut mode = Mode::new();
    let mut last_result = QueryReturn::new();
    let mut input_string = String::new();

    if let Some(x) = env::args().collect::<Vec<String>>().get(1) {
        input_string = "input ".to_string() + x;
        match process_cmd(&input_string, &mut factbase, &mut mode, &mut last_result) {
            Ok(val) => {
                if let Some(qr) = val {
                    last_result = qr
                }
            }
            Err(e) => { println!("{}", e) }
        }
    }

    input_string.clear();
    loop {
        print!("{}", PROMPT);

        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input_string)
            .expect("Failed to read line.");

        let user_cmd = input_string.trim();
        if user_cmd.len() == 0 {
            continue;
        }

        match process_cmd(user_cmd, &mut factbase, &mut mode, &mut last_result) {
            Ok(val) => {
                if let Some(qr) = val {
                    last_result = qr
                }
            }
            Err(e) => { println!("{}", e) }
        }
        input_string.clear();
    }
}