// parse module

use crate::factbase::{Argument, Assertion, Condition, FactBase, Function, Term};
use crate::Mode;

/// parse_string_to_factbase: returns FactBase
pub fn parse_string_to_factbase(contents: String, mode: &Mode) -> Result<FactBase, String> {
    let mut factbase = FactBase::new();
    for (n, l) in contents.lines().enumerate() {
        if mode.verbose {
            println!("{}: {}", n, l);
        }
        let line: String = l.split_whitespace().collect();
        if line.starts_with('#') || line.len() == 0 {
            continue;
        }
        let function = match parse_function(line) {
            Ok(f) => f,
            Err(e) => {
                return Err(format!("{} on line #{}: \"{}\"", e, n + 1, l));
            }
        };
        if function.is_fact() {
            factbase.facts.add(function);
        } else if function.is_action() {
            factbase.actions.add(function)
        } else {
            factbase.inferences.add(function)
        }
    }
    Ok(factbase)
}


/// parse_function: returns Function
pub(crate) fn parse_function(line: String) -> Result<Function, String> {
    let sec1: Vec<&str> = line.split(':').collect();
    let term = parse_term(sec1[0])?;
    let mut conditions: Vec<Condition> = vec![];
    let mut assertions: Vec<Assertion> = vec![];
    if sec1.len() > 1 {
        let sec2: Vec<&str> = sec1[1].split('>').collect();
        conditions = parse_condition_list(sec2[0])?;
        if sec2.len() > 1 {
            assertions = parse_assertion_list(sec2[1])?;
        }
    }
    let mut function = Function::new(term);
    function.conditions = conditions;
    function.assertions = assertions;

    // Check: negations not allowed on inferences (or actions)
    if function.is_inference() && function.term.is_negation() {
        return Err(format!("Negated function \"{}\"is invalid", function.term));
    }

    // literals not allowed in facts.
    // fixme not allowing literals in facts here is preventing literals in queries. Not good! Need a different solution.
    // if function.is_fact() {
    //     for arg in &function.term.arguments {
    //         if arg.is_literal() {
    //             return Err(format!("Literal argument is invalid in fact \"{}\" ", function.term));
    //         }
    //     }
    // }

    // literals not allowed in assertions
    if function.is_action() {
        for assert in &function.assertions {
            for arg in &assert.term.arguments {
                if arg.is_literal() {
                    return Err(format!("Literal argument \"{}\" invalid in assert", arg));
                }
            }
        }
    }

    match function.normalize() {
        Ok(_) => {Ok(function)}
        Err(e) => {Err(e)}
    }
}


/// parse_condition_list: comma delimited list of terms, returns Vec<Condition>
fn parse_condition_list(list_string: &str) -> Result<Vec<Condition>, String> {
    let mut clist: Vec<Condition> = vec![];
    for t in list_string.split("),") {
        clist.push(Condition::new(parse_term(t)?));
    }
    Ok(clist)
}


/// parse_assertion_list: comma delimited list of terms, returns Vec<Assertion>
fn parse_assertion_list(list_string: &str) -> Result<Vec<Assertion>, String> {
    let mut alist: Vec<Assertion> = vec![];
    for t in list_string.split("),") {
        alist.push(Assertion::new(parse_term(t)?));
    }
    Ok(alist)
}


/// parse_term: name(arg, arg, arg ...), returns Term
fn parse_term(term_string: &str) -> Result<Term, String> {
    // Get the name
    let items: Vec<&str> = term_string.split('(').collect();
    if items.len() < 2 {
        return Err(format!("Expecting arguments in \"{}\"", term_string));
    }
    let mut name = match items.get(0) {
        Some(t) => *t,
        None => return Err(format!("Expecting term name in \"{}\"", term_string)),
    };
    if name.len() == 0 {
        return Err(format!("Expecting term name in \"{}\"", term_string));
    }
    let is_negation = name.chars().next().unwrap() == '!';
    if is_negation {
        name = &name[1..]
    }
    for c in name.chars() {
        if !c.is_alphanumeric() && c != '_' {
            return Err(format!("Term name must be alphanumeric or \'_\' in \"{}\"", term_string));
        }
    }

    // Get arguments
    let mut a = items[1];
    if items[1].chars().last().unwrap() == ')' {
        a = items[1].strip_suffix(')').unwrap();
    }
    let arg_list = parse_arguments(a)?;

    // Assemble the Term
    let name = name.into();
    let t = Term::new(name, is_negation, arg_list);
    Ok(t)
}


/// parse_arguments: [=]arg, [=]arg, [=]arg ... returns Vec<Argument>
fn parse_arguments(arg_string: &str) -> Result<Vec<Argument>, String> {
    // Arguments separated by commas ...
    let items: Vec<&str> = arg_string.split(',').collect();
    if items.len() == 0 {
        return Err(format!("Expecting arguments in \"{}\"", arg_string));
    }

    // check if argument is_literal and create Argument accordingly ...
    let mut arg_list: Vec<Argument> = vec![];
    let mut a: &str;
    for i in items {
        a = i;
        let mut chars = i.chars();
        let is_literal = match chars.next() {
            Some(c) => c == '=',
            None          => return Err(format!("Expecting argument in {}", arg_string))
        };
        if is_literal {
            a = chars.as_str();
        }
        for c in a.chars() {
            if !c.is_alphanumeric() && c != '_' {
                return Err(format!("Argument name must be alphanumeric or \'_\' in \"{}\"", arg_string));
            }
        }
        let arg = a.into();
        arg_list.push(Argument::new(arg, is_literal))
    }
    Ok(arg_list)
}