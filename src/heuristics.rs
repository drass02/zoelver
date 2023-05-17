
use crate::factbase::{FactBase, Function, FunctionList, Term};
use crate::query::{eval_inference, query, QueryResult};
use crate::Mode;
use std::cmp;
use std::collections::{HashMap};
use std::ops::Add;

pub(crate) fn h_add(
    goal: &Function,
    fbase: &FactBase,
    mode: &mut Mode,
) -> Result<usize, String> {
    h_generic(usize::add, goal, fbase, mode)
}

pub(crate) fn h_max(
    goal: &Function,
    fbase: &FactBase,
    mode: &mut Mode,
) -> Result<usize, String> {
    h_generic(cmp::max, goal, fbase, mode)
}


/// Compute the h_add or h_max cost of a goal, given a current fact base
fn h_generic(
    addmax: fn(usize, usize) -> usize,
    goal: &Function,
    fbase: &FactBase,
    mode: &mut Mode,
) -> Result<usize, String> {

    let mut facts = fbase.facts.clone();
    let inferences = &fbase.inferences;
    let actions = &fbase.actions;

    let mut fact_costs:FactCostSet = facts.list.iter().map(|x| (x.term.clone(), 0)).collect();
    let mut action_costs = ActionCostSet::new();

    loop {
        //  action layer
        for a in actions.list.iter() {
            if let Ok(bindings) = inference_bindings(a, &facts, &inferences, &actions, mode){
                for bound_action in bindings {
                    let cost = inference_cost(&bound_action, &fact_costs, addmax)?;
                    action_costs.insert(bound_action, cost);
                }
            }
        }

        // fact layer
        let mut all_costs_same = true; // break if true by end of fact layer

        for (bound_action, action_cost) in action_costs.iter() {
            for fact in bound_action.assertions.iter() {
                let fact_cost_check = fact_costs.get(&fact.term);
                match fact_cost_check {
                    Some(fact_cost) => {
                        if action_cost < fact_cost {
                            fact_costs.insert(fact.term.clone(), *action_cost); // update cost
                            all_costs_same = false;
                        }
                    }
                    None => {
                        facts.list.push(Function::new(fact.term.clone()));
                        all_costs_same = false;
                    }
                }
            }
        }

        // inferences
        for inf in inferences.list.iter(){
            if let Ok(bindings) = inference_bindings(inf, &facts, &inferences, &actions, mode){
                for bound_inference in bindings{
                    let cost = inference_cost(&bound_inference, &fact_costs, addmax)?;
                    fact_costs.insert(bound_inference.term, cost);
                }
            }
        }

        if all_costs_same {
            break;
        }
    }

    let cost = match query(&goal, &facts, &inferences, &FunctionList::new(), mode){
        Ok(_) => {
            if goal.is_fact(){
                let cost_check = fact_costs.get(&goal.term);
                match cost_check {
                    Some(&cost) => Ok(cost),
                    None => Err("heuristic computation found path to goal fact, but cost is missing from fact_costs".to_string())
                }
            } else {
                let bindings = inference_bindings(&goal, &facts, &inferences, &actions, mode)?;
                inference_cost(&bindings[0], &fact_costs, addmax)
            }
        }
        Err(_) => {
            Ok(usize::MAX)
        }
    };

    if mode.verbose{
        match cost {
            Ok(c) => {println!("Heuristic cost = {}", c);}
            Err(ref e) => {println!("Failed to get heuristic cost: {}", e);}
        }
    }
    cost
}
// fn bind_qr_to_function(function, qr){
//     bindings = vec![];
//     for valtuple in qr {
//         get_offset ... bind_goal_values_from(valtuple, function);
//         let relevant_facts = vec![];
//         for condition in function {
//             apply offsets ... bind_goal_values_to(function, condition);
//             relevant_facts.push();
//         }
//         bindings.push(relevant_facts);
//     }
//     bindings
// }

type FactCostSet = HashMap<Term, usize>;
type ActionCostSet = HashMap<Function, usize>;

/// Compute the cost of a bound function (action/inference) by inspecting the cost of its pre-conditions
fn inference_cost(function: &Function, fact_costs: &FactCostSet, addmax: fn(usize, usize) -> usize) -> Result<usize, String> {
    let mut f_cost = 0;
    for cond in function.conditions.iter() {
        let cond_cost = fact_costs.get(&cond.term)
            .ok_or_else(|| "Action precondition not found in cost list")?;
        f_cost = addmax(f_cost, *cond_cost);
    }
    if function.is_action(){
        Ok(f_cost + 1)
    } else if function.is_inference(){
        Ok(f_cost)
    } else {
        Err("inference_cost() called on a fact in heuristic evaluation".to_string())
    }
}

fn inference_bindings(func: &Function, facts: &FunctionList, inferences: &FunctionList, actions: &FunctionList, mode: &mut Mode)
                      -> Result<Vec<Function>, String>{
    let qr = eval_inference(func, func, facts, inferences, actions, mode)?;
    let bindings: Vec<Function> = vec![]; // bind_qr(func, qr);
    Ok(bindings)
}
