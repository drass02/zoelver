
use crate::factbase::{Argument, FactBase, Function, FunctionList, Term};
use crate::query::{eval_inference, bind_values_to_function, query};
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

type FactCostSet = HashMap<Term, usize>;
type ActionCostSet = HashMap<Function, usize>;

/// Compute the h_add or h_max cost of a goal, given a current fact base
fn h_generic(
    addmax: fn(usize, usize) -> usize,
    goal: &Function,
    fbase: &FactBase,
    mode: &mut Mode,
) -> Result<usize, String> {
    let mut qmode = mode.clone();
    qmode.verbose = false;
    let mut facts = fbase.facts.clone();
    let inferences = &fbase.inferences;
    let actions = &fbase.actions;

    let mut fact_costs:FactCostSet = facts.list.iter().map(|x| (x.term.clone(), 0)).collect();
    let mut action_costs = ActionCostSet::new();

    let mut fact_costs_changing = true; // starts each loop false, becomes true if we update a fact cost
    let mut loop_count: usize = 0;
    while fact_costs_changing {
        loop_count += 1;
        fact_costs_changing = false;

        // inferences
        for inf in inferences.list.iter(){
            let bindings = inference_bindings(inf, &facts, &inferences, &actions, &mut qmode)?;
            for bound_inference in bindings.list {
                let cost = inference_cost(&bound_inference, &fact_costs, addmax)?;
                fact_costs.insert(bound_inference.term, cost);
            }
        }

        //  action layer
        for a in actions.list.iter() {
            let bindings = inference_bindings(a, &facts, &inferences, &actions, &mut qmode)?;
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
                            fact_costs_changing = true;
                        }
                    }
                    None => {
                        facts.list.push(Function::new(fact.term.clone()));
                        fact_costs.insert(fact.term.clone(), *action_cost);
                        fact_costs_changing = true;
                    }
                }
            }
        }
        //
        // if mode.verbose{
        //  println!("costs after {} loops:", loop_count);
        //     println!("FACTS:");
        //     for (fact,cost) in fact_costs.iter(){
        //         println!("fact: {}, cost: {}", fact, cost);
        //     }
        //     println!("ACTIONS:");
        //     for (action, cost) in action_costs.iter(){
        //         println!("action: {}, cost: {}", action.term, cost)
        //     }
        //}
    }

    // this breaks if goal uses literals. However, the terms in the fact base all have
    // is_literal = false in their arguments, so there isn't an easy way to look up
    // the cost of a goal with literals anyway
    let qr = query(&goal, &facts, &inferences, &actions, &mut qmode)?;
    if qr.status{
        let mut bound_costs:Vec<(Term, usize)> = vec![];
        for valtup in qr.values {
            let mut new_args: Vec<Argument> = vec![];
            let mut bound_goal = goal.clone().term;
            for arg in valtup {
                new_args.push(Argument::new(arg, false));
            }
            bound_goal.arguments = new_args;
            if let Some(&cost) = fact_costs.get(&bound_goal){
                bound_costs.push( (bound_goal, cost) );
            }
        }
        let(bound_goal, cost) = bound_costs.iter()
            .min_by_key(|(_, c)| c)
            .ok_or_else(||format!("The goal [{}] is true, but no bindings exist in cost list", goal.term))?;
        if mode.verbose{
            println!("Terminated heuristic eval after {} loops. Goal={}, Cost = {}", loop_count, bound_goal, cost);
        }
        Ok(*cost)
    } else {
        Ok(usize::MAX)
    }
}

/// Compute the cost of a bound function (action/inference) by inspecting the cost of its pre-conditions
fn inference_cost(function: &Function, fact_costs: &FactCostSet, addmax: fn(usize, usize) -> usize) -> Result<usize, String> {
    let mut f_cost = 0;
    for cond in function.conditions.iter() {
        let cond_cost = fact_costs.get(&cond.term)
            .ok_or_else(|| format!("Inference precondition not found in cost list\
                \n    Pre: {}\n   Inf: {}", cond.term, function))?;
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
