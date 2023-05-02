// solve.rs

use crate::factbase::{Argument, Assertion, FactBase, Function, FunctionList, Term};
use crate::Mode;
use crate::query::{query, eval_inference, QueryReturn, ValTuple};

#[derive(Clone)]
struct Action {
    term: Term,
    val_tuples: Vec<ValTuple>,
    assertions: Vec<Assertion>,
}
impl Action {
    fn new(term: Term, val_tuples: Vec<ValTuple>, assertions:Vec<Assertion>) -> Self {
        Self { term, val_tuples, assertions }
    }
}
#[derive(Clone)]
struct SolveNode {
    id: usize,
    parent: usize,
    cost: u32,
    history: Term,
    facts: FunctionList,
    valid_actions: Vec<Action>,
}
impl SolveNode {
    fn new(id: usize, parent: usize, cost: u32, history: Term, facts: FunctionList) -> Self {
        Self { id, parent, cost, history, facts, valid_actions: vec![] }
    }
    fn is_empty(&self) -> bool {
        self.valid_actions.is_empty()
    }
    fn eval(&mut self, factbase: &FactBase, mode: &mut Mode) -> Result<(), String>{
        for function in &factbase.actions.list {
            let qr = eval_inference(function, function, factbase, mode)?;
            if qr.status {
                // todo eliminate clones -- maybe just point to the action in the factbase.
                let action = Action::new(
                                function.term.clone(),
                             qr.values,
                            function.assertions.clone());
                self.valid_actions.push(action);
            }
        }
        Ok(())
    }
    /// apply_asserts(): applies required assertions and returns a new node holding the new state
    fn apply_asserts(&self, val_tuple: &ValTuple, valid_action: &Action) -> SolveNode {
        let mut new_node = SolveNode::new(0,
                                          self.id,
                                          self.cost,
                                          valid_action.term.clone(),
                                          self.facts.clone());
        for assertion in &valid_action.assertions {
            let mut args = Vec::with_capacity(val_tuple.len());
            for val in val_tuple {
                args.push(Argument::new(*val, false));
            }
            let func = Function::new(Term::new(assertion.term.name, assertion.term.is_negation(), args));
            if func.term.is_negation() {
                new_node.facts.list.retain(|f| *f != func);
            } else {
                new_node.facts.list.push(func);
            }
        }
        new_node
    }
    /// node.poke: apply the next valid action to node; returns the action taken and a new node holding the changed state
    fn poke(&mut self) -> Option<SolveNode> {
        if self.is_empty() {
            None
        } else if let Some(val_tuple) = self.valid_actions[0].val_tuples.pop() {
            Some(self.apply_asserts(&val_tuple, &self.valid_actions[0]))
        } else if let Some(_) = self.valid_actions.pop() {
            if let Some(val_tuple) = self.valid_actions[0].val_tuples.pop() {
                Some(self.apply_asserts(&val_tuple, &self.valid_actions[0]))
            } else {
                None
            }
        } else {
            None
        }
    }
    /// get_history: return the history of the node
    fn get_history(&self, node_list: &Vec<SolveNode>) -> Vec<Term> {
        if self.id == 0 {
            vec![self.history.clone()]
        } else {
            let mut history = node_list[self.parent].get_history(&node_list);
            history.push(self.history.clone()); // todo eliminate clone()
            history

        }
    }
}

pub(crate) type SolveResult = Result<SolveReturn, String>;
pub(crate) struct SolveReturn {
    pub(crate) qr: QueryReturn,
    pub(crate) history: Vec<Term>
}

/// solve: solve for <goal> using factbase
pub(crate) fn solve(goal: &Function, factbase: &mut FactBase, mode: &mut Mode) -> SolveResult {

    let mut fbase = factbase.clone();   // todo eliminate clone()
    let mut new_nodes:Vec<SolveNode> = vec![];
    let mut used_nodes:Vec<SolveNode> = vec![];
    let mut solve_iterations = 0;

    // set up the initial node
    let mut node = SolveNode::new(0, 0, 0, Term::blank(), fbase.facts.clone());
    node.eval(&fbase, mode)?;
    let mut qr = query(goal, &fbase, mode)?;

    // loop until we find a solution or something breaks ...
    while !qr.status {

        // otherwise, poke the current node and test if it worked ...
        if let Some(mut new_node) = node.poke() {
            new_node.id = new_nodes.len();
            new_nodes.push(new_node);
            fbase.facts = node.facts.clone(); // todo eliminate clone()
            qr = query(goal, &fbase, mode)?;

        } else if new_nodes.len() == 0 {
            return Err(format!("I tried everything and nothing worked. I give up ..."));

        } else {
            used_nodes.push(node.clone()); // todo eliminate clone()
            let mut node = new_nodes.pop().unwrap();
            node.eval(&fbase, mode)?
        }

        // go again
        solve_iterations += 1;
        if solve_iterations > mode.max_solve_iterations {
            return Err(format!("Max solve iterations exceeded."));
        }
    }

    let sr = SolveReturn {
        qr: QueryReturn { status: false, values: vec![] },
        history: node.get_history(&used_nodes)
    };
    Ok(sr)
}