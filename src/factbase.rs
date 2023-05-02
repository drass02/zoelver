/// factbase.rs

use std::fmt;
use std::fmt::{Formatter};
use symbol::Symbol;
use crate::Mode;


/// Argument
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub struct Argument {
    pub(crate) name: Symbol,
    is_literal: bool,
}
impl Argument {
    #[inline]
    pub(crate) fn new(name:Symbol, is_literal: bool) -> Argument {
        Self { name, is_literal}
    }
    #[inline]
    pub(crate) fn is_literal(&self) -> bool {self.is_literal}
}
impl fmt::Display for Argument {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.is_literal {
            write!(f, "=").unwrap();
        }
        write!(f, "{}", self.name)
    }
}

/// Term
#[derive(Debug, Clone)]
pub struct Term {
    pub(crate) name: Symbol,
    is_negation: bool,
    pub(crate) arguments: Vec<Argument>,
}
impl PartialEq for Term {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.arguments.len() == other.arguments.len()
    }
}

impl Term {
    #[inline]
    pub(crate) fn new(name: Symbol, is_negation: bool, arguments: Vec<Argument>) -> Term {
        Self { name, is_negation, arguments }
    }
    #[inline]
    pub(crate) fn blank() -> Term {Self {name: "".into(), is_negation: false, arguments: vec![]}}
    #[inline]
    pub(crate) fn is_negation(&self) -> bool {self.is_negation}
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.is_negation {
            write!(f, "!").unwrap();
        }
        write!(f, "{}(", self.name).unwrap();
        for a in self.arguments.iter().take(1) {
            write!(f, "{}", a).unwrap();
        }
        for a in self.arguments.iter().skip(1) {
            write!(f, ", {}", a).unwrap();
        }
        write!(f, ")")
    }
}

/// Condition
#[derive(Debug, Clone)]
pub struct Condition {
    pub(crate) term: Term,
    // todo flag if args in function and condition is the same. no need for binding from values.
    pub(crate) from_arg_map: Vec<Option<usize>>,
    pub(crate) to_arg_map: Vec<Option<usize>>,
    // todo don't seem to need to_arg_map ... ???
    pub(crate) merge_map: Vec<Option<usize>>
}
impl Condition {
    #[inline]
    pub(crate) fn new(term: Term) -> Condition {
        Self {term, from_arg_map: vec![], to_arg_map: vec![], merge_map: vec![] }
    }
    #[inline]
    pub(crate) fn is_negation(&self) -> bool {
        self.term.is_negation
    }
}

/// Assertion
#[derive(Debug, Clone)]
pub struct Assertion {
    pub(crate) term: Term,
    pub(crate) to_arg_map: Vec<Option<usize>>
}
impl Assertion {
    #[inline]
    pub(crate) fn new(term: Term) -> Assertion {
        Self { term, to_arg_map: vec![] }
    }
}

/// Function
#[derive(Clone)]
pub struct Function {
    pub(crate) term: Term,
    pub(crate) conditions: Vec<Condition>,
    pub(crate) assertions: Vec<Assertion>
}
impl PartialEq for Function {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.term.name == other.term.name && self.term.arguments.len() == other.term.arguments.len()
    }
}
impl Function {
    #[inline]
    pub(crate) fn new(term:Term) -> Function {
        Self {term, conditions: vec![], assertions: vec![] }
    }
    #[inline]
    pub fn is_fact(&self) -> bool {
        self.conditions.len() == 0
    }
    #[inline]
    pub fn is_inference(&self) -> bool {
        self.conditions.len() > 0
    }
    #[inline]
    pub fn is_multi_inference(&self) -> bool {
        self.conditions.len() > 1
    }
    #[inline]
    pub fn is_action(&self) -> bool {
        self.assertions.len() != 0
    }


    /// normalize: pre-processing on the function to improve query performance.
    pub fn normalize(&mut self) -> Result<(), String> {

        // for inferences with multiple conditions:
        //   (1) sort inference conditions so negations are together and last, and
        //   (2) generate argument maps.
        if self.is_multi_inference() {
            self.conditions.sort_by_key(|k| k.is_negation());
            // self.conditions.reverse();
            self.make_multi_maps()?;

        }

        // for single-condition inferences: build 'from' and 'to' argument maps for each conditions
        else if self.is_inference() {
            for ix in 0..self.conditions.len() {
                self.conditions[ix].from_arg_map = self.make_from_map(&self.conditions[ix].term.arguments);
                self.conditions[ix].to_arg_map   = self.make_to_map(&self.conditions[ix].term.arguments);
            }
        }

        // for actions only, generate 'to argument' maps for each assertion
        if self.is_action() {
            for ix in 0..self.assertions.len() {
                self.assertions[ix].to_arg_map   = self.make_to_map(&self.assertions[ix].term.arguments);
            }
        }
        Ok(())
    }


    /// make_to_map: map function arguments to condition arguments and assertion arguments.
    fn make_to_map(&self, to_arguments: &Vec<Argument>) -> Vec<Option<usize>> {
        let mut arg_map: Vec<Option<usize>> = vec![];
        for arg in to_arguments {
            arg_map.push(self.term.arguments.iter().position(|a| a == arg));
        }
        arg_map
    }

    /// make_from_map: map condition argument values back to function arguments.
    fn make_from_map(&self, from_arguments: &Vec<Argument>) -> Vec<Option<usize>> {
        let mut arg_map: Vec<Option<usize>> = vec![];
        for term_arg in &self.term.arguments {
            arg_map.push(from_arguments.iter().position(|a| a == term_arg));
        }
        arg_map
    }


    /// make_multi_maps: sets arg_maps for multi-inferences
    // Conditions for multi-inferences are merged together during evaluation. Each conditions results are merged with
    // accumulated results to that point. Therefore merge_map[x] in a condition holds the position that the xth argument
    // in the accumulated result has in the prior results, or None if not present. Similarly,
    // from_arg_map[x] holds the position that the xth argument in the accumulated has in the goal, or None if not present.
    // On the other hand, to_arg_maps reflect the positions of arguments before any conditions are evaluated.
    fn make_multi_maps(&mut self) -> Result<(), String> {

        // Ensure that we are dealing with a multi_inference.
        if !self.is_multi_inference() {
            return Err(format!("Merge map requested for single condition inference {}. Invalid.", self.term));
        }

        // work from right to left, processing the current arguments. next_args accumulates arguments for next pass.
        let mut current_arguments = self.conditions[self.conditions.len()-1].term.arguments.clone();
        let mut next_arguments: Vec<Argument>;

        for cx in (1..self.conditions.len()).rev() {

            // merge_map considers the right most condition and the one to its left
            let left_condition = &self.conditions[cx-1];

            // accumulate arguments for the next iteration to reflect joins, as follows:
            // if left_condition is not a negation: keep all arguments from it, and add only arguments
            // from current condition that are not shared.
            if !self.conditions[cx-1].is_negation() {
                next_arguments = self.conditions[cx-1].term.arguments.clone();

            // otherwise if left_condition is a negation: don't include any arguments from it, and add
            // all arguments from the current condition.
            } else {
                next_arguments = self.conditions[cx].term.arguments.clone();
            }

            // record the position that each current argument holds in the left condition
            // for non-negations, add argument to next_args if None is found
            let mut merge_map: Vec<Option<usize>> = vec![];
            for arg in &current_arguments {
                merge_map.push(left_condition.term.arguments.iter().position(|a| a == arg));
                if !self.conditions[cx - 1].is_negation() {
                    if let Some(None) = merge_map.last() {
                        next_arguments.push(*arg);
                    }
                }
            }

            // Make the other maps: to_map based on the original arguments, and from_map based on merged ones.
            self.conditions[cx].to_arg_map   = self.make_to_map(&self.conditions[cx].term.arguments);
            self.conditions[cx].from_arg_map = self.make_from_map(&current_arguments);


            // Store the merge map into the condition and set up current_arguments for nect pass.
            self.conditions[cx].merge_map = merge_map;

            // set current_arguments for next pass
            current_arguments = next_arguments;
        }

        // make from and to maps for the final condition
        self.conditions[0].to_arg_map   = self.make_to_map(&self.conditions[0].term.arguments);
        self.conditions[0].from_arg_map = self.make_from_map(&current_arguments);

        Ok(())
    }

}
impl fmt::Display for Function {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.term).unwrap();
        if self.conditions.len() > 0 {
            write!(f, ": ").unwrap();
            for c in self.conditions.iter().take(1) {
                write!(f, "{}", c.term).unwrap();
            }
            for c in self.conditions.iter().skip(1) {
                write!(f, ", {}", c.term).unwrap();
            }
        }
        if self.assertions.len() > 0 {
            write!(f, "\n    > ").unwrap();
            for a in self.assertions.iter().take(1) {
                write!(f, "{}", a.term).unwrap();
            }
            for a in self.assertions.iter().skip(1) {
                write!(f, ", {}", a.term).unwrap();
            }
        }
        write!(f, "")
    }
}

/// FunctionList
#[derive(Clone)]
pub struct FunctionList {
    pub(crate) list: Vec<Function>
}
impl FunctionList {
    #[inline]
    pub(crate) fn new() -> FunctionList { Self { list: vec![] } }
    #[inline]
    pub(crate) fn add(&mut self, function: Function) {
        self.list.push(function);
    }
}
impl fmt::Display for FunctionList {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for function in &self.list {
            write!(f, "{}\n", function).unwrap();
        }
        write!(f, "")
    }
}

/// FactBase
#[derive(Clone)]
pub struct FactBase {
    pub(crate) facts: FunctionList,
    pub(crate) inferences: FunctionList,
    pub(crate) actions: FunctionList
}
impl FactBase {
    #[inline]
    pub(crate) fn new() -> FactBase {
        Self { facts:FunctionList::new(), inferences:FunctionList::new(), actions:FunctionList::new() }
    }
    #[inline]
    pub(crate) fn find(&self, other:&Function, mode: &Mode) -> Vec<&Function> {
        let mut list:Vec<&Function> = vec![];
        if mode.query_facts {
            for function in &self.facts.list {
                if function == other {
                    list.push(function);
                }
            }
        }
        if mode.query_inferences {
            for function in &self.inferences.list {
                if function == other {
                    list.push(function);
                }
            }
        }
        // if mode.query_actions {
        //     for function in &self.actions.list {
        //         if function == other {
        //             list.push(function);
        //         }
        //     }
        // }
        list
    }
}
impl fmt::Display for FactBase {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.facts).unwrap();
        write!(f, "{}", self.inferences).unwrap();
        write!(f, "{}", self.actions)
    }
}
