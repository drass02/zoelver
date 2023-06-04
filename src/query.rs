// query.rs

use std::fmt;
use std::fmt::Formatter;
use crate::symbol::Symbol;
use crate::factbase::{Argument, Condition, Function, FunctionList, Term};
use crate::Mode;

pub(crate) type ValTuple = Vec<Symbol>;
pub(crate) type QueryResult = Result<QueryReturn, String>;

#[derive(PartialEq)]
pub struct QueryReturn {
    pub(crate) status: bool,
    pub(crate) values: Vec<ValTuple>
}
impl QueryReturn {
    pub fn new() -> QueryReturn {
        Self { status: false, values: vec![] }
    }
    pub fn to_string(&self) -> String {
        let mut s = format!("{}:", self.status);
        for tuple in &self.values {
            for val in tuple.iter().take(1) {
                s = s + format!("{}", val).as_str();
            }
            for val in tuple.iter().skip(1) {
                s = s + format!(",{}", val).as_str();
            }
            s = s + format!(":").as_str();
        }
        s
    }
    pub fn from(data: &str) -> QueryReturn {
        let mut qr:QueryReturn = QueryReturn::new();
        let items: Vec<&str> = data.split_terminator(":").collect();
        for item in items.iter().take(1) {
            qr.status = *item == "true";
        }
        for item in items.iter().skip(1) {
            let args: Vec<&str> = item.split(",").collect();
            let mut tuple: ValTuple = vec![];
            for a in args {
                let symbol: Symbol = a.into();
                tuple.push(symbol);
            }
            qr.values.push(tuple);
        }
        qr
    }
}
impl fmt::Display for QueryReturn {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}\n", self.status).unwrap();
        for tuple in &self.values {
            write!(f, "(").unwrap();
            for v in tuple.iter().take(1) {
                write!(f, "{}", v).unwrap();
            }
            for v in tuple.iter().skip(1) {
                write!(f, ", {}", v).unwrap();
            }
            write!(f, ")\n").unwrap();
        }
        write!(f,"")
    }
}


/// query: execute query of <goal> on <factbase>.
pub(crate) fn query(goal: &Function,
                    facts: &FunctionList,
                    inferences: &FunctionList,
                    actions: &FunctionList, mode: &mut Mode) -> QueryResult {
    mode.deepest_query = 0;
    mode.query_level = 0;
    _query(goal, facts, inferences, actions, mode)
}


/// _query: recursive entry point for query, same as above.
fn _query(goal: &Function,
          facts: &FunctionList,
          inferences: &FunctionList,
          actions: &FunctionList, mode: &mut Mode) -> QueryResult {
    if mode.verbose {
        println!("{}query: {}", "..".repeat(mode.query_level as usize), goal);
    }
    mode.query_level += 1;
    if mode.query_level > mode.max_query_level {
        return Err(format!("Max query depth {} exceeded solving {}.", mode.max_query_level, goal));
    }
    if mode.query_level > mode.deepest_query {
        mode.deepest_query = mode.query_level
    }

    // evaluate pre-condition functions
    let functions = find(facts, inferences, actions, &goal, mode);
    let mut query_return: QueryReturn = QueryReturn { status: false, values: vec![] };
    for function in functions {
        let mut function_return = if function.is_fact() {
            eval_fact(goal, function)?
        } else {
            eval_inference(goal, function, facts, inferences, actions, mode)?
        };
        // append the results of each function to QueryReturn with OR for status
        query_return.status  = query_return.status || function_return.status;
        query_return.values.append(function_return.values.as_mut());
    }

    if goal.term.is_negation() {
        query_return.status = !query_return.status;
    }
    if mode.query_level == 0 {
        return Err(format!("Query level underflow solving \"{}\".", goal));
    } else {
        mode.query_level -= 1;
    }
    // println!("{} = {}", goal, query_return);
    Ok(query_return)
}


#[inline]
pub(crate) fn find<'a>(facts: &'a FunctionList,
                       inferences: &'a FunctionList,
                       actions: &'a FunctionList, other:&Function, mode: &Mode) -> Vec<&'a Function> {
    let mut list:Vec<&Function> = vec![];
    if mode.query_facts {
        for function in &facts.list {
            if function.is_match(other) {
                list.push(function);
            }
        }
    }
    if mode.query_inferences {
        for function in &inferences.list {
            if function.is_match(other) {
                list.push(function);
            }
        }
    }
    if mode.query_actions {
        for function in &actions.list {
            if function.is_match(other) {
                list.push(function);
            }
        }
    }
    list
}



#[inline]
/// eval_inference: evaluate dependent conditions through recursive calls, return results
pub(crate) fn eval_inference(goal: &Function, 
                             function: &Function,
                             facts: &FunctionList,
                             inferences: &FunctionList,
                             actions: &FunctionList, mode: &mut Mode) -> QueryResult {
    let mut prior_is_negation = false;
    let mut inference_return:QueryReturn = QueryReturn { status: true, values: vec![] };
    let mut mode_facts_only = Mode {
        query_inferences: false,
        ..*mode
    };

    for (cx, condition) in &mut function.conditions.iter().enumerate() {
        let new_goal:Function = bind_values_to_condition(goal, condition);
        let condition_return = if goal.term.name == condition.term.name { // use facts only for self-references
             _query(&new_goal, facts, inferences, actions, &mut mode_facts_only)?
        } else {
             _query(&new_goal, facts, inferences, actions, mode)?
        };

        if cx > 0 {
            let op = if !condition.is_negation() && !prior_is_negation { MergeOp::JOIN } else { MergeOp::DIFF };
            inference_return = merge_results(inference_return, condition_return, &condition.merge_map, op, mode);
            // if condition.is_negation() {
            //     inference_return.status = !inference_return.status;
            // }
            prior_is_negation = condition.is_negation();
        } else {
            inference_return.values = condition_return.values;
            inference_return.status = condition_return.status;
        }
    }

    inference_return.values = bind_values_from(goal, &function.conditions[0], &inference_return);
    mode.stats_inferences_processed += 1;

    Ok(inference_return)
}
/// MergeOp
/// Join - reject tuples where any value in common do not match. Otherwise, include values not in common in combined tuple.
/// Diff - include all tuples in the inference result and reject tuples in the condition where all values in common match.
#[derive(Debug)]
enum MergeOp {
    JOIN,
    DIFF,
}

#[inline]
/// merge_results: <inf_return> carries the results for the whole inference so far. <cond_return> has the most recent
/// results to be merged. The function returns the merged results through either a Join or Diff operation.
fn merge_results(inf_return: QueryReturn, cond_return: QueryReturn, map: &Vec<Option<usize>>, op: MergeOp, mode: &mut Mode) -> QueryReturn {

    let mut new_return: QueryReturn = QueryReturn { status: false, values: vec![] };
    let mut all_tuples_matched:bool;
    let mut all_args_matched:bool;

    if mode.stats_avg_join_size > 0.0 {
        mode.stats_avg_join_size = (mode.stats_avg_join_size + (inf_return.values.len() + cond_return.values.len()) as f32) / 3.0;
    } else {
        mode.stats_avg_join_size = (inf_return.values.len() + cond_return.values.len()) as f32 / 2.0;
    }

    new_return.values = Vec::with_capacity(inf_return.values.len());
    for i_tuple in inf_return.values {
        all_tuples_matched = true;
        for c_tuple in &cond_return.values {
            let mut join_tuple = i_tuple.clone();
            all_args_matched = true;
            for (vx, &value) in c_tuple.iter().enumerate() {
                mode.stats_tuples_compared += 1;
                match map[vx] {
                    Some(x) => {if value != i_tuple[x] { all_args_matched = false; break }},
                    None =>          {if let MergeOp::JOIN = op { join_tuple.push(value) }}
                }
            }
            match op {
                MergeOp::JOIN =>  if all_args_matched { new_return.values.push(join_tuple) }
                MergeOp::DIFF =>  if all_args_matched { all_tuples_matched = false; break }
            }
        }
        match op {
            MergeOp::JOIN => { } ,
            MergeOp::DIFF => if all_tuples_matched { new_return.values.push(i_tuple) },
        }
    }
    new_return.status = !new_return.values.is_empty();
    mode.stats_merges_performed += 1;
    new_return
}


#[inline]
/// eval_fact: Returns values for fact. Status will be false if any literal values in the goal do not match those in the fact.
fn eval_fact(goal: &Function, function: &Function) -> QueryResult {
    let mut values: ValTuple = Vec::with_capacity(goal.term.arguments.len());
    for (ax, arg) in goal.term.arguments.iter().enumerate() {
        if arg.is_literal() && (arg.name != function.term.arguments[ax].name) {
            return Ok(QueryReturn{status: false, values: vec![]})
        } else {
            values.push(function.term.arguments[ax].name);
        }
    }
    Ok(QueryReturn {status: true, values: vec![values]})
}


#[inline]
/// bind_values_to_condition: bind values from <goal> to <condition> according to <to_arg_map>.
/// Returns new function with goal values in place.
fn bind_values_to_condition(goal: &Function, condition: &Condition) -> Function {
    let mut new_args: Vec<Argument> = Vec::with_capacity(goal.term.arguments.len());
    for ax in 0..condition.term.arguments.len() {
        new_args.push(if let Some(x) = condition.to_arg_map[ax] {
            goal.term.arguments[x].clone()
        } else {
            condition.term.arguments[ax].clone()
        });
    }
    Function::new(Term::new(condition.term.name, condition.term.is_negation(), new_args))
}


/// bind_values_to_function: bind values from a <query_return> to all terms of said function
/// returns a vector of functions with all values instantiated.
#[inline]
pub(crate) fn bind_values_to_function(function: &Function, qr: &QueryReturn) -> Result<FunctionList, String> {
    let mut func = function.clone();
    if qr.values.len() > 0 && qr.values[0].len() != function.term.arguments.len() {
        return Err(format!("Number of arguments in function prototype \"{}\" do not match passed values: ... {}", function.term, qr));
    }
    let mut flist = FunctionList::new();
    for valtuple in &qr.values {
        for (vx, val) in valtuple.iter().enumerate() {
            let arg = Argument::new(val.clone(), false);
            func.term.arguments[vx] =  arg;
            for condition in &mut func.conditions {
                for (cx, ax) in condition.to_arg_map.iter().enumerate() {
                    if let Some(x) = ax {
                        if *x == vx {
                            condition.term.arguments[cx] = arg;
                        }
                    }
                }
            }
            for assertion in &mut func.assertions {
                for (cx, ax) in assertion.to_arg_map.iter().enumerate() {
                    if let Some(x) = ax {
                        if *x == vx {
                            assertion.term.arguments[cx] = arg;
                        }
                    }
                }
            }
        }
        flist.add(func.clone());
    }
    Ok(flist)
}

/// bind_values_from: bind values from a condition <query_return> back to <goal>.
/// Returns a new Vec<ValTuple> w/ values bound. if goal has literals, only tuples with matching values are returned.
#[inline]
fn bind_values_from(goal:&Function, condition: &Condition, query_return: &QueryReturn) -> Vec<ValTuple> {
    let mut keep_it: bool;
    let mut new_query_values: Vec<ValTuple> = Vec::with_capacity(query_return.values.len());
    // for all tuples in the QueryReturn
    for tuple in &query_return.values {
        let mut new_tuple: Vec<Symbol> = Vec::with_capacity(goal.term.arguments.len() + condition.term.arguments.len());
        keep_it = true;
        // for each argument in the goal
        for (ax, arg) in goal.term.arguments.iter().enumerate() {
            let value = if let Some(x) = condition.from_arg_map[ax] { tuple[x] } else if let Some(_x) = tuple.get(ax) { tuple[ax] } else { tuple[0] }; // this value will be ignored so there is no harm in substituting.
            // If the goal is a literal, we include only those tuples matching names.
            if !arg.is_literal() || (arg.is_literal() && arg.name == value) {
                new_tuple.push(value);
            } else if arg.is_literal() {
                keep_it = false;
                break
            }
        }
        if keep_it {
            new_query_values.push(new_tuple);
        }
    }
    // dedup if new values have fewer elements that original result.
    if new_query_values.len() > 0 && new_query_values[0].len() < query_return.values[0].len() {
        dedup(&mut new_query_values);
    }
    new_query_values
}


#[inline]
/// dedup: remove duplicates from Vec<ValTuple> in place. Sorts as a side-effect.
fn dedup(values: &mut Vec<ValTuple>) {
    values.sort();
    values.dedup();
}