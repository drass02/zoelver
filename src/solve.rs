// solve.rs

use std::collections::VecDeque;
use std::{fmt, time};
use std::fmt::Formatter;
use crate::factbase::{Argument, Assertion, FactBase, Function, FunctionList, Term};
use crate::{Mode, novelty};
use crate::query::{query, eval_inference, QueryReturn, ValTuple};
use crate::SolveStrategy::{IW, BFS};

#[derive(Clone, Debug)]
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
    history: (Term, ValTuple),
    facts: FunctionList,
    changes: Vec<Term>,
    valid_actions: Vec<Action>,
}
impl fmt::Display for SolveNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let args = self.history.1.iter().map(|v| Argument::new(*v, false)).collect();
        let action = Term::new(self.history.0.name,false, args);
        write!(f, "Node[{}]: parent[{}], action: {}", self.id, self.parent, action)
    }
}
impl SolveNode {
    fn new(id: usize, parent: usize, cost: u32, history: (Term, ValTuple), facts: FunctionList, changes: Vec<Term>) -> Self {
        Self { id, parent, cost, history, facts, changes, valid_actions: vec![] }
    }
    fn is_empty(&self) -> bool {
        self.valid_actions.is_empty()
    }

    fn eval(&mut self, factbase: &FactBase, mode: &mut Mode) -> Result<(), String>{
        for function in &factbase.actions.list {
            let qr = eval_inference(function, function, factbase, mode)?;
            if qr.status {
                // todo eliminate clones -- maybe just point to the action in the factbase.
                let action = Action::new(function.term.clone(), qr.values,
                            function.assertions.clone());
                self.valid_actions.push(action);
            }
        }
        mode.stats_nodes_expanded += 1;
        Ok(())
    }
    /// apply_asserts(): applies required assertions and returns a new node holding the new state
    fn apply_asserts(&self, val_tuple: &ValTuple, action: &Action) -> Result<SolveNode,String> {
        let mut new_facts = self.facts.clone(); // todo add a couple of entries prevent reallocs?
        let mut changes = vec![];
        for assertion in &action.assertions {
            if assertion.term.arguments.len() > assertion.to_arg_map.len() {
                return Err(format!("Arguments len[{}] mistmatch to to_arg_map len[{}] in applying {}",
                            val_tuple.len(), assertion.to_arg_map.len(), action.term))
            }
            // format the fact as a function
            let args = assertion.term.arguments.iter().enumerate()
                .map(|(ix, val)|
                    if let Some(x) = assertion.to_arg_map[ix] { Argument::new(val_tuple[x],false) } else { *val })
                .collect();
            let func = Function::new(Term::new(assertion.term.name,
                                               assertion.term.is_negation(), args));
            changes.push(func.term.clone());
            // apply it
            if func.term.is_negation() { //fixme: .retain() is not working due to partialeq on Function.
                // println!("Assert {}: ", &func);
                new_facts.list.retain(|f| *f != func);  // todo how does this work with alloc size.
            } else {
                // println!("Assert {}: ", &func);
                new_facts.list.push(func);
            }
        }
        Ok(SolveNode::new(0, self.id, self.cost, (action.term.clone(), val_tuple.clone()), new_facts, changes))
    }
    /// node.poke: apply the next valid action to node; returns a new node holding the changed state
    fn poke(&mut self, mode: &mut Mode) -> Result<Option<SolveNode>, String> {
        if mode.verbose {
            print!("Poke [{}] -> ", self.id);
        }
        let mut last = self.valid_actions.len();
        if last > 0 {
            last -= 1;
        }
        if self.is_empty() {
            return Ok(None)
        } else if let Some(val_tuple) = self.valid_actions[last].val_tuples.pop() {
            mode.stats_nodes_created += 1;
            return Ok(Some(self.apply_asserts(&val_tuple, &self.valid_actions[last])?))
        } else if let Some(_v) = self.valid_actions.pop() {
            if !self.valid_actions.is_empty() {
                let last = self.valid_actions.len()-1;
                if let Some(val_tuple) = self.valid_actions[last].val_tuples.pop() {
                    mode.stats_nodes_created += 1;
                    return Ok(Some(self.apply_asserts(&val_tuple, &self.valid_actions[last])?))
                }
            }
        }
        Ok(None)
    }
    /// get_history: return the history of the node
    fn get_history(&self, node_list: &Vec<SolveNode>) -> Vec<(usize, Term)> {
        if self.id == 0 {
            vec![]
        } else {
            let mut history = node_list[self.parent].get_history(&node_list);
            let t = Term::new(self.history.0.name, false,
                          self.history.1.iter().map(|s| Argument::new(*s,false)).collect());
            history.push((self.id, t) );
            history
        }
    }
}

pub(crate) type SolveResult = Result<SolveReturn, String>;
pub(crate) struct SolveReturn {
    pub(crate) qr: QueryReturn,
    pub(crate) history: Vec<(usize, Term)>
}

/// solve: solve for <goal> using factbase
pub(crate) fn solve(goal: &Function, factbase: &mut FactBase, mode: &mut Mode) -> SolveResult {
    match mode.solve_strategy {
        BFS => {bfs_solve(goal, factbase, mode)}
        IW => {iw_solve(goal, factbase, mode)}
    }
}

/// iterative width solve, up to width 2
fn iw_solve(goal: &Function, factbase: &mut FactBase, mode: &mut Mode) -> SolveResult {
    let start_time = time::Instant::now();
    let mut quiet = Mode { verbose: false, ..*mode };
    let mut fbase = factbase.clone();   // todo eliminate clone()
    let mut new_nodes:VecDeque<SolveNode> = VecDeque::with_capacity(10);
    let mut used_nodes:Vec<SolveNode> = Vec::with_capacity(50);
    mode.solve_iterations = 0;
    let root = SolveNode::new(0, 0, 0, (Term::blank(), vec![]), fbase.facts.clone(), vec![]);
    let mut node = root.clone();
    node.eval(&fbase, &mut quiet)?;

    /* ---------IW--------- */
    let mut nov = novelty::Novelty::new();
    /* -------------------- */

    let mut qr = query(goal, &fbase, &mut quiet)?;
    while !qr.status {
        if let Some(mut new_node) = node.poke(mode)? {
            new_node.id = used_nodes.len() + new_nodes.len() + 1;
            if mode.verbose {
                println!("Create {}", new_node);
            }
            // check if created node is a solution
            fbase.facts.list = new_node.facts.list.clone(); // todo eliminate clone
            qr = query(goal, &fbase, &mut quiet)?;
            if qr.status {
                used_nodes.push(node.clone());
                node = new_node;
                break
            }
            /* ---------IW--------- */
            let node_is_novel = nov.digest(new_node.changes.clone(), new_node.facts.clone()); //todo: no clone
            /* -------------------- */
            if node_is_novel {
                new_nodes.push_back(new_node);
            } else {
                mode.stats_nodes_pruned += 1;
                if mode.verbose {
                    println!("Prune {}", new_node)
                }
            }
        } else if new_nodes.is_empty() {
            // todo: investigate why history is all whacky upon restart
            if !nov.is_novelty_two(){
                nov.set_novelty_two();
                node = root.clone();
                node.eval(&factbase, &mut quiet)?;
                new_nodes = VecDeque::with_capacity(10);
                used_nodes = Vec::with_capacity(50);
                if mode.verbose {
                    println!("\nEntering novelty 2 search ----------------------------")
                }
            } else {
                return Err(format!("I tried everything and nothing worked. I give up ..."));
            }
        } else {
            used_nodes.push(node.clone()); // todo eliminate clone()
            node = new_nodes.pop_front().unwrap();
            if mode.verbose {
                println!("\nSelect Node[{}]", node.id);
                // print!("{}", node.facts);
            }
            // check if selected node is a solution
            fbase.facts.list = node.facts.list.clone(); // todo eliminate clone
            // qr = query(goal, &fbase, &mut quiet)?;
            node.eval(&fbase, &mut quiet)?;
            mode.stats_nodes_expanded += 1;
        }
        mode.solve_iterations += 1;
        if mode.solve_iterations > mode.max_solve_iterations {
            return Err(format!("Max solve iterations exceeded."));
        }
    }
    if mode.verbose {
        println!("Solution IDs: {:?}", hist_ids(&node, &used_nodes));
    }

    mode.stats_inferences_processed = quiet.stats_inferences_processed;
    mode.stats_merges_performed = quiet.stats_merges_performed;
    mode.stats_tuples_compared = quiet.stats_tuples_compared;
    mode.stats_avg_join_size = quiet.stats_avg_join_size;
    mode.deepest_query = quiet.deepest_query;

    let sr = SolveReturn { qr, history: node.get_history(&used_nodes) };
    mode.stats_solve_time = start_time.elapsed();
    Ok(sr)
}
fn hist_ids(node: &SolveNode, node_list: &Vec<SolveNode>) -> Vec<usize>{
    if node.id == 0 {
        vec![]
    } else {
        let mut ids = hist_ids(&node_list[node.parent], &node_list);
        ids.push(node.id);
        ids
    }
}
/// breadth first search
fn bfs_solve(goal: &Function, factbase: &mut FactBase, mode: &mut Mode) -> SolveResult {
    let start_time = time::Instant::now();
    let mut quiet = Mode { verbose: false, ..*mode };
    let mut fbase = factbase.clone();   // todo eliminate clone()
    let mut new_nodes:VecDeque<SolveNode> = VecDeque::with_capacity(10);
    let mut used_nodes:Vec<SolveNode> = Vec::with_capacity(50);
    mode.solve_iterations = 0;
    let mut node = SolveNode::new(0, 0, 0, (Term::blank(), vec![]), fbase.facts.clone(), vec![]);
    node.eval(&fbase, &mut quiet)?;

    let mut qr = query(goal, &fbase, &mut quiet)?;
    while !qr.status {
        if let Some(mut new_node) = node.poke(mode)? {
            new_node.id = used_nodes.len() + new_nodes.len() + 1;
            if mode.verbose {
                println!("Create {}", new_node);
            }
            // check if created node is a solution
            fbase.facts.list = new_node.facts.list.clone(); // todo eliminate clone
            qr = query(goal, &fbase, &mut quiet)?;
            if qr.status {
                used_nodes.push(node.clone());
                node = new_node;
                break
            }
            new_nodes.push_back(new_node);
        } else if new_nodes.is_empty() {
            return Err(format!("I tried everything and nothing worked. I give up ..."));
        } else {
            used_nodes.push(node.clone()); // todo eliminate clone()
            node = new_nodes.pop_front().unwrap();
            if mode.verbose {
                println!("\nSelect Node[{}]", node.id);
                // print!("{}", node.facts);
            }
            // check if selected node is a solution
            fbase.facts.list = node.facts.list.clone(); // todo eliminate clone
            // qr = query(goal, &fbase, &mut quiet)?;
            node.eval(&fbase, &mut quiet)?;
            mode.stats_nodes_expanded += 1;
        }
        mode.solve_iterations += 1;
        if mode.solve_iterations > mode.max_solve_iterations {
            return Err(format!("Max solve iterations exceeded."));
        }
    }

    mode.stats_inferences_processed = quiet.stats_inferences_processed;
    mode.stats_merges_performed = quiet.stats_merges_performed;
    mode.stats_tuples_compared = quiet.stats_tuples_compared;
    mode.stats_avg_join_size = quiet.stats_avg_join_size;
    mode.deepest_query = quiet.deepest_query;

    let sr = SolveReturn { qr, history: node.get_history(&used_nodes) };
    mode.stats_solve_time = start_time.elapsed();
    Ok(sr)
}