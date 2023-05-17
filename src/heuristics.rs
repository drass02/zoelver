
use crate::factbase::{FactBase, Function, FunctionList, Term};
use crate::query::{eval_inference, query, bind_values_to_function};
use crate::Mode;
use std::cmp;
use std::collections::{HashMap};
use std::ops::Add;


#[derive(Copy, Clone)]
pub(crate) enum HeuristicType{
    HAdd,
    HMax
}
impl HeuristicType {
    /// compute the heuristic cost for a goal, using relaxed fact base fbase
    pub(crate) fn get_cost(&self, goal: &Function, fbase: &FactBase, mode: &mut Mode)
    -> Result<usize, String>{
        match self {
            Self::HAdd => h_generic(usize::add, goal, fbase, mode),
            Self::HMax => h_generic(cmp::max, goal, fbase, mode)
        }
    }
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

    let mut fact_costs_changing = true; // starts each loop false, becomes true if we update a fact cost
    let mut loop_count: usize = 0;
    while {
        loop_count += 1;
        let costs_changed_last_pass = fact_costs_changing;
        fact_costs_changing = false;
        costs_changed_last_pass
    } {
        // inferences
        for inf in inferences.list.iter(){
            let bindings = inference_bindings(inf, &facts, &inferences, &actions, mode)?;
            for bound_inference in bindings.list {
                let cost = inference_cost(&bound_inference, &fact_costs, addmax)?;
                fact_costs.insert(bound_inference.term, cost);
            }
        }

        //  action layer
        for a in actions.list.iter() {
            let bindings = inference_bindings(a, &facts, &inferences, &actions, mode)?;
            for bound_action in bindings.list {
                let cost = inference_cost(&bound_action, &fact_costs, addmax)?;
                action_costs.insert(bound_action, cost);
            }
        }

        // fact layer
        for (bound_action, action_cost) in action_costs.iter() {
            for fact in bound_action.assertions.iter() {
                match fact_costs.get(&fact.term) {
                    Some(fact_cost) => {
                        if action_cost < fact_cost {
                            fact_costs.insert(fact.term.clone(), *action_cost); // update cost
                            fact_costs_changing = false;
                        }
                    }
                    None => {
                        facts.list.push(Function::new(fact.term.clone()));
                        fact_costs.insert(fact.term.clone(), *action_cost);
                        fact_costs_changing = false;
                    }
                }
            }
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
                inference_cost(&bindings.list[0], &fact_costs, addmax)
            }
        }
        Err(_) => {
            Ok(usize::MAX)
        }
    };

    if mode.verbose{
        println!("Terminated Heuristic eval after {} loops", loop_count);
        match cost {
            Ok(c) => {println!("Heuristic cost = {}", c);}
            Err(ref e) => {println!("Failed to get heuristic cost: {}", e);}
        }
    }
    cost
}

type FactCostSet = HashMap<Term, usize>;
type ActionCostSet = HashMap<Function, usize>;

/// Compute the cost of a bound function (action/inference) by inspecting the cost of its pre-conditions
fn inference_cost(function: &Function, fact_costs: &FactCostSet, addmax: fn(usize, usize) -> usize) -> Result<usize, String> {
    let mut f_cost = 0;
    for cond in function.conditions.iter() {
        let cond_cost = fact_costs.get(&cond.term)
            .ok_or_else(|| format!("Action precondition not found in cost list\
                \n    Pre: {}\n   Action: {}", cond.term, function))?;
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
                      -> Result<FunctionList, String>{
    let qr = eval_inference(func, func, facts, inferences, actions, mode)?;
    let bindings: FunctionList = bind_values_to_function(func, &qr)?;
    Ok(bindings)
}
