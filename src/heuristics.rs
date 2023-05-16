/*
use crate::factbase::{FactBase, Function, FunctionList, Term};
use crate::query::{eval_inference, query, QueryResult};
use crate::Mode;
use std::cmp;
use std::collections::{HashMap};
use std::ops::Add;

pub(crate) fn h_add(
    goal: Function,
    fbase: FactBase,
    mode: &mut Mode,
) -> Result<usize, String> {
    h_generic(usize::add, goal, fbase, mode)
}

pub(crate) fn h_max(
    goal: Function,
    fbase: FactBase,
    mode: &mut Mode,
) -> Result<usize, String> {
    h_generic(cmp::max, goal, fbase, mode)
}

// fn bind_qr_to_function(function, qr){
//     bindings = vec![]
//     for valtuple in qr {
//         get_offset ... bind_goal_values_from(valtuple, function);
//         let relevant_facts = vec![];
//         for condition in function {
//             apply offsets ... bind_goal_values_to(function, condition);
//             relevant_facts.push()
//         }
//         bindings.push(relevant_facts);
//     }
//     bindings
// }

type FactCostSet = HashMap<Term, usize>;
type ActionCostSet = HashMap<Function, usize>;

/// Compute the cost of a bound function (action/inference) by inspecting the cost of its pre-conditions
fn function_cost(function: &Function, fact_costs: &FactCostSet, addmax: fn(usize, usize) -> usize) -> Result<usize, String> {
    let mut f_cost = 0;
    for cond in function.conditions.iter() {
        let cond_cost = fact_costs.get(&cond.term)
            .ok_or_else(|| "Action precondition not found in cost list")?;
        f_cost = addmax(f_cost, *cond_cost);
    }
    if function.is_action(){
        Ok(f_cost + 1)
    } else {
        Ok(f_cost)
    }
}

/// Compute the h_add or h_max cost of a goal, given a current fact base
fn h_generic(
    addmax: fn(usize, usize) -> usize,
    goal: Function,
    mut fbase: FactBase,
    mode: &mut Mode,
) -> Result<usize, String> {

    fbase.negation_normalize()?;
    fbase.relax();
    let mut facts = fbase.facts;
    let inferences = fbase.inferences;
    let mut actions = fbase.actions;

    let mut fact_costs = FactCostSet::new(); //::from(facts.list.iter().map(|x| (x, 0)).collect());
    let mut action_costs = ActionCostSet::new();

    let get_bindings = |func| {
        let qr = eval_inference(func, func, &facts, &inferences, &actions, mode)?;
        let bindings:Vec<Function> = vec![]; // bind_qr(func, qr);
        Ok::<Vec<Function>, String>(bindings)
    };

    loop {
        //  action layer
        for a in actions.list.iter() {
            if let Ok(bindings) = get_bindings(a){
                for bound_action in bindings {
                    let cost = function_cost(&bound_action, &fact_costs, addmax)?;
                    action_costs.insert(bound_action, cost);
                }
            }
        }

        // fact layer
        let mut all_costs_same = true; // break if true by end of fact layer

        for (bound_action, action_cost) in action_costs {
            let asserts = bound_action.assertions;
            for fact in asserts {
                if !fact_costs.contains_key(&fact.term) {
                    facts.list.push(Function::new(fact.term.clone()));
                    all_costs_same = false;
                } else {
                    let Some(&fact_cost) = fact_costs.get(&fact.term);
                    if action_cost < fact_cost {
                        fact_costs.insert(fact.term, action_cost);
                        all_costs_same = false;
                    }
                }
            }
        }

        // inferences
        for inf in inferences.list.iter(){
            if let Ok(bindings) = get_bindings(inf){
                for bound_inference in bindings{
                    let cost = function_cost(&bound_inference, &fact_costs, addmax)?;
                    fact_costs.insert(bound_inference.term, cost);
                }
            }
        }

        if all_costs_same {
            break;
        }
    }

    match query(&goal, &facts, &inferences, &FunctionList::new(), mode){
        Ok(_) => {
            let bindings = get_bindings(&goal)?;
            function_cost(&bindings[0], &fact_costs, addmax)
        }
        Err(_) => {
            Ok(usize::MAX)

        }
    }

}
*/