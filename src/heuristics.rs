use std::collections::HashSet;
use crate::factbase::Term;
use crate::solve::Action;
#[derive(Clone, Copy)]
enum F{
    ADD,
    MAX
}
fn h_add(goals: Vec<Term>, state: HashSet<Term>, actions: Vec<Action>) -> f32 {
    h(goals, state, HashSet::new(), F::ADD, actions)
}

fn h_max(goals: Vec<Term>, state: HashSet<Term>, actions: Vec<Action>) -> f32 {
    h(goals, state, HashSet::new(), F::MAX, actions)
}

fn h(goals: Vec<Term>, state: HashSet<Term>, mut seen: HashSet<&Term>, func: F, actions: Vec<Action>) -> f32{
    let h2 = |new_goals: Vec<Term>| -> f32 {
        h(new_goals, state, seen, func, actions)
    };

    if goals.iter().all(|x| state.contains(x)){
        0.
    } else if goals.iter().all(|x| seen.contains(x)){
        f32::INFINITY
    } else if goals.len() > 1 {
        let costs = goals.iter().map(|&x| h2(vec![x]));
        match func{
            F::ADD => costs.sum() + 1,
            F::MAX => costs.reduce(|a,b|f32::max(a,b)).unwrap() + 1. // goals.len()>1 therefore no panic possible
        }
    } else {
        let goal = &goals[0];
        seen.insert(goal);
        actions.iter()
            .filter(|&a| a.assertions.contains(goal))
            .map(h2(goals))
            .min()
    }
}