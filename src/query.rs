// query.rs

use symbol::Symbol;
use crate::factbase::{Argument, Condition, FactBase, Function, Term};
use crate::Mode;

type ValTuple = Vec<Symbol>;
type QueryValues = Vec<ValTuple>;
type QueryResult = Result<QueryReturn, String>;

pub(crate) struct QueryReturn {
    status: bool,
    values: QueryValues
}


/// query: execute query of <goal> on <factbase>.
pub(crate) fn query(goal: &Function, factbase: &FactBase, mode: &mut Mode) -> QueryResult {
    mode.deepest_query = 0;
    mode.query_level = 0;
    _query(goal, factbase, mode)
}


/// _query: recursive entry point for query, same as above.
fn _query(goal: &Function, factbase: &FactBase, mode: &mut Mode) -> QueryResult {

    if mode.verbose {
        println!("{}query: {}", "..".repeat(mode.query_level as usize), goal);
    }

    mode.query_level += 1;
    if mode.query_level > mode.deepest_query {
        mode.deepest_query = mode.query_level
    }
    if mode.query_level > mode.max_query_level {
        return Err(format!("Max query depth {} exceeded solving {}.", mode.max_query_level, goal));
    }

    // find the functions we need to work on
    let functions = factbase.find(&goal, mode);
    let mut query_return: QueryReturn = QueryReturn { status: false, values: vec![] };

    // evaluate each function we found
    for function in functions {
        let mut function_return = if function.is_fact() {
            eval_fact(goal, function, factbase)?
        } else {
            eval_inference(goal, function, factbase, mode)?
        };
        query_return.status  = query_return.status || function_return.status;
        query_return.values.append(function_return.values.as_mut());
    }

    dedup(&mut query_return.values);

    Ok(query_return)
}


/// eval_inference: evaluate dependent conditions through recursive calls, return results
fn eval_inference(goal: &Function, function: &Function, factbase: &FactBase, mode: &mut Mode) -> QueryResult {
    let mut inference_return:QueryReturn = QueryReturn { status: false, values: vec![] };
    for condition in &function.conditions {
        let new_goal:Function = bind_goal_values_to(goal, condition);
        let mut condition_return:QueryReturn;
        if new_goal.term.name == condition.term.name {
            let save_query_inferences = mode.query_inferences;
            let save_query_actions = mode.query_actions;
            mode.query_inferences = false;
            mode.query_actions = false;
            condition_return = _query(&new_goal, &factbase, mode)?;
            mode.query_inferences = save_query_inferences;
            mode.query_actions = save_query_actions;
        } else {
            condition_return = _query(&new_goal, &factbase, mode)?;
        }
        //process the result
        if condition.is_negation() {
            condition_return.status = !condition_return.status;
        }
        inference_return.status = inference_return.status && condition_return.status;
        inference_return.values.append(&mut bind_goal_values_from(goal, condition, condition_return));

    }
    Ok(inference_return)
}

#[inline]
// eval_fact - Facts are always true and values are the fact argument names themselves.
fn eval_fact(_goal: &Function, function: &Function, _factbase: &FactBase) -> QueryResult {
    // fixme: store facts without is_literal so there is no need to iterate here.
    Ok(QueryReturn {status: true, values: vec![function.term.arguments.iter().map(|x| x.name).collect()]})
}

#[inline]
/// bind_goal_values_to: bind values from <goal> to <condition> according to <to_arg_map>
fn bind_goal_values_to(goal: &Function, condition: &Condition) -> Function {
    let mut new_args: Vec<Argument> = Vec::with_capacity(goal.term.arguments.len());
    for ax in 0..condition.term.arguments.len() {
        new_args.push(if let Some(x) = condition.to_arg_map[ax] {
            goal.term.arguments[x].clone()
        } else {
            condition.term.arguments[ax].clone()
        });
    }
    Function::new(Term::new(goal.term.name, goal.term.is_negation(), new_args))
}

/// bind_goal_values_from: bind values from <query_return> back to <goal>
#[inline]
fn bind_goal_values_from(goal:&Function, condition: &Condition, query_return: QueryReturn) -> Vec<ValTuple> {

    // fixme --- need to filter results if there are literals in <goal>

    let mut new_query_values: Vec<ValTuple> = Vec::with_capacity(query_return.values.len());
    for tuple in query_return.values {
        let mut new_tuple: Vec<Symbol> = Vec::with_capacity(goal.term.arguments.len());
        for ax in 0..goal.term.arguments.len() {
            new_tuple.push(if let Some(x) = condition.from_arg_map[ax] { tuple[x] } else { tuple[ax] });
        }
        new_query_values.push(new_tuple);
    }
    new_query_values
}

#[inline]
// dedup Query Values ... Expensive. Should be called only when necessary
fn dedup(values: &mut QueryValues) {
    values.sort();
    values.dedup();
}

pub(crate) fn format_query_return(goal: &Function, query_return: QueryReturn, _mode: &Mode) -> String {

    let mut string = format!("{} = {}\n", goal, query_return.status);
    for tuple in query_return.values {
        string = string + &*format!("(");
        for v in tuple.iter().take(1) {
            string = string + &*format!("{}", v);
        }
        for v in tuple.iter().skip(1) {
            string = string + &*format!(", {}", v);
        }
        string = string + &*format!(")\n");
    }
    string
}