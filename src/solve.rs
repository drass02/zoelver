// solve.rs

use std::collections::{HashMap, VecDeque};
use std::{fmt, time};
use std::fmt::{Formatter};
use crate::factbase::{Argument, Assertion, FactBase, Function, FunctionList, Term};
use crate::{HeuristicType, Mode, novelty};
use crate::query::{query, eval_inference, QueryReturn, ValTuple};
use crate::SolveStrategy::{IW, BFS, H};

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
    hcost: usize,
    cost_so_far: usize,
    history: (Term, ValTuple),
    facts: FunctionList,
    changes: Vec<Term>,
    valid_actions: Vec<Action>,
    extra_history: Vec<(Term, ValTuple, usize)>
}
impl fmt::Display for SolveNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let args = self.history.1.iter().map(|v| Argument::new(*v, false)).collect();
        let action = Term::new(self.history.0.name,false, args);
        write!(f, "Node[{}]: parent[{}], action: {}", self.id, self.parent, action)
    }
}
impl SolveNode {
    fn new(id: usize, parent: usize, cost: usize, history: (Term, ValTuple), facts: FunctionList, changes: Vec<Term>) -> Self {
        Self { id, parent, hcost: cost, cost_so_far: 0, history, facts, changes, valid_actions: vec![], extra_history: vec![] }
    }
    fn is_empty(&self) -> bool {
        self.valid_actions.is_empty()
    }

    fn eval(&mut self,
            inferences: &FunctionList,
            actions: &FunctionList, mode: &mut Mode) -> Result<(), String>{
        for function in &actions.list {
            let qr = eval_inference(function, function, &self.facts, inferences, actions, mode)?;
            if qr.status {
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
        let mut new_facts = self.facts.clone();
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
            if func.term.is_negation() {
                // println!("Assert {}: ", &func);
                new_facts.list.retain(|f| (*f).term.name != func.term.name || *f.term.arguments != func.term.arguments);
            } else {
                // println!("Assert {}: ", &func);
                new_facts.list.push(func);
            }
        }
        Ok(SolveNode::new(0, self.id, self.hcost, (action.term.clone(), val_tuple.clone()), new_facts, changes))
    }
    /// node.poke: apply the next valid action to node; returns a new node holding the changed state
    fn poke(&mut self, mode: &mut Mode) -> Result<Option<SolveNode>, String> {
        if mode.verbose && self.id % mode.progress == 0{
            print!("Poke [{}] -> ", self.id);
        }
        let mut last = self.valid_actions.len();
        if last > 0 {
            last -= 1;
        }
        if self.is_empty() {
            return Ok(None)
        // use up any tuples remaining in the current action.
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
            let term = Term::new(self.history.0.name, false,
                             self.history.1.iter().map(|s| Argument::new(*s,false)).collect());
            history.push( (self.id, term) );
            history
        }
    }

    fn true_cost(&self) -> usize {
        self.cost_so_far.saturating_add(self.hcost)
    }
}

pub(crate) type SolveResult = Result<SolveReturn, String>;
pub(crate) struct SolveReturn {
    pub(crate) qr: QueryReturn,
    pub(crate) history: Vec<(usize, Term)>
}

/// solve: solve for <goal> using factbase
pub(crate) fn solve(goal: &Function, factbase: &mut FactBase, mode: &mut Mode) -> SolveResult {
    let start_time = time::Instant::now();
    let r:SolveResult = match mode.solve_strategy {
        BFS => bfs_solve(goal, factbase, mode),
        IW => iw_solve(goal, factbase, mode),
        H(f) => h_solve(goal, factbase, mode, f),
    };
    mode.stats_solve_time = start_time.elapsed();
    r
}

/// solve by lazy best-first search with hmax or hadd
/// goal is checked on node selection
fn h_solve(goal: &Function, factbase: &mut FactBase, mode: &mut Mode, addmax: HeuristicType) -> SolveResult {
    let mut query_mode = Mode { verbose: false, query_actions: false, ..*mode };
    let mut eval_mode = Mode { verbose: false, query_actions: true, ..*mode };
    let mut new_nodes: VecDeque<SolveNode> = VecDeque::with_capacity(mode.capacity_new_nodes);
    let mut used_nodes: Vec<SolveNode> = Vec::with_capacity(mode.capacity_used_nodes);
    mode.solve_iterations = 0;

    let no_negations = {
        let mut new = factbase.clone();
        new.refactor_negations()?;
        new
    };
    let mut relaxed = {
        let mut new = no_negations.clone();
        new.relax()?;
        new
    };

    let mut depth_table: HashMap<Vec<Function>, usize> = HashMap::new();
    let cost = addmax.get_cost(&goal, &relaxed, mode)?;
    let mut node = SolveNode::new(0, 0, cost, (Term::blank(), vec![]), no_negations.facts.clone(), vec![]);
    node.eval(&no_negations.inferences, &no_negations.actions, &mut eval_mode)?;

    let mut qr = query(goal, &no_negations.facts, &no_negations.inferences, &no_negations.actions, &mut query_mode)?;
    while !qr.status {
        // try next action from node
        if let Some(mut new_node) = node.poke(mode)? {
            new_node.id = used_nodes.len() + new_nodes.len() + 1;
            new_node.extra_history = node.extra_history.clone();
            new_node.extra_history.push((new_node.history.0.clone(), new_node.history.1.clone(), node.id));
            if mode.verbose && new_node.id % mode.progress == 0{
                println!("Create {}", new_node);
            }
            new_node.hcost = node.hcost -1;
            new_node.cost_so_far = node.cost_so_far + 1;

            // only keep a node if its reached via cheapest path to its state (so far)
            let keep_node = match depth_table.get(&new_node.facts.list) {
                Some(&cost_so_far) => cost_so_far < new_node.cost_so_far, // node is cheapest
                None => true // state is new
            };

            if keep_node {
                depth_table.insert(new_node.facts.list.clone(), new_node.cost_so_far);
                new_nodes.push_back(new_node);
            }

            // no new action, if no new nodes, then we're out of options.
        } else if new_nodes.is_empty() {
            mode.add_stats(query_mode);
            mode.add_stats(eval_mode);
            return Err(format!("I tried everything and nothing worked. I give up ..."));
            // try the new node.
        } else {
            used_nodes.push(node);
            let idx = new_nodes.iter()
                .enumerate()
                .min_by_key(|(_i, x)| (x.true_cost(), x.id))
                .expect("New node list is empty, despite having just made sure it was not")
                .0;
            node = new_nodes.swap_remove_back(idx).expect("index out of bounds when selecting node to poke");
            if node.true_cost() == usize::MAX {
                return Err(format!("Min cost node has infinite cost. Goal unreachable"));
            }
            if mode.verbose && node.id % mode.progress == 0{
                println!("\nSelect Node[{}] (hcost={}, depth={})", node.id, node.hcost, node.cost_so_far);
                // print!("{}", node.facts);
            }
            // check if selected node satisfies goal
            qr = query(goal, &node.facts, &no_negations.inferences, &no_negations.actions, &mut query_mode)?;
            if qr.status { break }
            // expand the selected node
            node.eval(&no_negations.inferences, &no_negations.actions, &mut eval_mode)?;
            node.hcost = {
                relaxed.facts = node.facts;
                let cost = addmax.get_cost(&goal, &relaxed, mode)?;
                node.facts = relaxed.facts;
                cost
            };
            mode.stats_nodes_expanded += 1;
        }
        mode.solve_iterations += 1;
        if mode.solve_iterations > mode.max_solve_iterations {
            mode.add_stats(query_mode);
            mode.add_stats(eval_mode);
            return Err(format!("Max solve iterations exceeded."));
        }
    }

    mode.add_stats(query_mode);
    mode.add_stats(eval_mode);

    let sr = SolveReturn { qr, history: extra_history_thingy(node.extra_history) };
    Ok(sr)
}

fn extra_history_thingy(thing: Vec<(Term, ValTuple, usize)>) -> Vec<(usize, Term)>{
    thing.iter().map(|(t,v,id)|
        (*id, Term::new(t.name, false, v.iter().map(|s| Argument::new(*s,false)).collect())))
        .collect()
}

/// iterative width solve, up to width 2
/// goal is checked on node creation
fn iw_solve(goal: &Function, factbase: &mut FactBase, mode: &mut Mode) -> SolveResult {
    let mut query_mode = Mode { verbose: false, query_actions: false, ..*mode };
    let mut eval_mode  = Mode { verbose: false, query_actions: true, ..*mode };
    let mut new_nodes:VecDeque<SolveNode> = VecDeque::with_capacity(mode.capacity_new_nodes);
    let mut used_nodes:Vec<SolveNode> = Vec::with_capacity(mode.capacity_used_nodes);
    mode.solve_iterations = 0;
    let root = SolveNode::new(0, 0, 0, (Term::blank(), vec![]), factbase.facts.clone(), vec![]);
    let mut node = root.clone();
    node.eval(&factbase.inferences, &factbase.actions, &mut eval_mode)?;

    /* ---------IW--------- */
    let mut nov = novelty::Novelty::new(node.facts.clone(), factbase.generate_fluents()?);
    /* -------------------- */

    let mut qr = query(goal, &factbase.facts, &factbase.inferences, &factbase.actions, &mut query_mode)?;
    while !qr.status {
        if let Some(mut new_node) = node.poke(mode)? {
            new_node.id = used_nodes.len() + new_nodes.len() + 1;
            if mode.verbose && new_node.id % mode.progress == 0{
                println!("Create {}", new_node);
            }
            // check if created node is a solution
            qr = query(goal, &new_node.facts, &factbase.inferences, &factbase.actions, &mut query_mode)?;
            if qr.status {
                used_nodes.push(node);
                node = new_node;
                break
            }
            let node_is_novel = nov.digest(new_node.changes.clone(), new_node.facts.clone());
            if node_is_novel {
                new_nodes.push_back(new_node);
            } else {
                mode.stats_nodes_pruned += 1;
                if mode.verbose && new_node.id % mode.progress == 0{
                    println!("Prune {}", new_node)
                }
            }
        // no actions left on the current node --
        // if no other nodes to process, restart the process with another strategy or give up
        } else if new_nodes.is_empty() {
            if !nov.is_novelty_two(){
                nov.set_novelty_two();
                node = root.clone();
                node.eval(&factbase.inferences, &factbase.actions, &mut eval_mode)?;
                new_nodes = VecDeque::with_capacity(mode.capacity_new_nodes);
                used_nodes = Vec::with_capacity(mode.capacity_used_nodes);
                if mode.verbose {
                    println!("\nEntering novelty 2 search ----------------------------")
                }
            } else {
                mode.add_stats(query_mode);
                mode.add_stats(eval_mode);
                return Err(format!("I tried everything and nothing worked. I give up ..."));
            }
        // Select a new node to process.
        } else {
            used_nodes.push(node);
            node = new_nodes.pop_front().unwrap();
            if mode.verbose && node.id % mode.progress == 0{
                println!("\nSelect Node[{}]", node.id);
                // print!("{}", node.facts);
            }
            // check if selected node is a solution
            // qr = query(goal, &factbase.facts, &factbase.inferences, &factbase.actions, &mut quiet)?;
            // expand the selected node
            node.eval(&factbase.inferences, &factbase.actions, &mut eval_mode)?;
            mode.stats_nodes_expanded += 1;
        }
        mode.solve_iterations += 1;
        if mode.solve_iterations > mode.max_solve_iterations {
            mode.add_stats(query_mode);
            mode.add_stats(eval_mode);
            return Err(format!("Max solve iterations exceeded."));
        }
    }
    if mode.verbose {
        println!("Solution IDs: {:?}", hist_ids(&node, &used_nodes));
    }

    let sr = SolveReturn { qr, history: node.get_history(&used_nodes) };
    mode.add_stats(query_mode);
    mode.add_stats(eval_mode);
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
/// goal is checked on creation
fn bfs_solve(goal: &Function, factbase: &mut FactBase, mode: &mut Mode) -> SolveResult {
    let mut query_mode = Mode { verbose: false, query_actions: false, ..*mode };
    let mut eval_mode = Mode { verbose: false, query_actions: true, ..*mode };
    let mut new_nodes:VecDeque<SolveNode> = VecDeque::with_capacity(mode.capacity_new_nodes);
    let mut used_nodes:Vec<SolveNode> = Vec::with_capacity(mode.capacity_used_nodes);
    mode.solve_iterations = 0;
    let mut node = SolveNode::new(0, 0, 0, (Term::blank(), vec![]), factbase.facts.clone(), vec![]);
    node.eval(&factbase.inferences, &factbase.actions, &mut eval_mode)?;

    let mut qr = query(goal, &factbase.facts, &factbase.inferences, &factbase.actions, &mut query_mode)?;
    while !qr.status {
        // try next action from node
        if let Some(mut new_node) = node.poke(mode)? {
            new_node.id = used_nodes.len() + new_nodes.len() + 1;
            if mode.verbose && new_node.id % mode.progress == 0 {
                println!("Create {}", new_node);
            }
            // check if created node is a solution
            qr = query(goal, &new_node.facts, &factbase.inferences, &factbase.actions, &mut query_mode)?;
            if qr.status {
                used_nodes.push(node);
                node = new_node;
                break
            }
            new_nodes.push_back(new_node);
        // no new action, if no new nodes, then we're out of options.
        } else if new_nodes.is_empty() {
            mode.add_stats(query_mode);
            mode.add_stats(eval_mode);
            return Err(format!("I tried everything and nothing worked. I give up ..."));
        // try the new node.
        } else {
            used_nodes.push(node);
            node = new_nodes.pop_front().unwrap();
            if mode.verbose && node.id % mode.progress == 0 {
                println!("\nSelect Node[{}]", node.id);
                // print!("{}", node.facts);
            }
            // check if selected node is a solution
            // qr = query(goal, &factbase.facts, &factbase.inferences, &factbase.actions, &mut quiet)?;
            // expand the selected node
            node.eval(&factbase.inferences, &factbase.actions, &mut eval_mode)?;
            mode.stats_nodes_expanded += 1;
        }
        mode.solve_iterations += 1;
        if mode.solve_iterations > mode.max_solve_iterations {
            mode.add_stats(query_mode);
            mode.add_stats(eval_mode);
            return Err(format!("Max solve iterations exceeded."));
        }
    }

    mode.add_stats(query_mode);
    mode.add_stats(eval_mode);
    let sr = SolveReturn { qr, history: node.get_history(&used_nodes) };
    Ok(sr)
}