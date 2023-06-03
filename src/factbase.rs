/// factbase.rs

use std::fmt;
use std::collections::HashSet;
use std::fmt::{Formatter};
use itertools::{Itertools};
use crate::Mode;
use crate::query::eval_inference;
use crate::symbol::Symbol;


/// Argument
#[derive(PartialEq, Eq, Debug, Clone, Copy, Hash, Ord, PartialOrd)]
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
#[derive(Debug, Clone, Hash, PartialEq, Eq, Ord, PartialOrd)]
pub struct Term {
    pub(crate) name: Symbol,
    pub(crate) is_negation: bool,
    pub(crate) arguments: Vec<Argument>,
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
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct Condition {
    pub(crate) term: Term,
    pub(crate) from_arg_map: Vec<Option<usize>>,
    pub(crate) to_arg_map: Vec<Option<usize>>,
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Assertion {
    pub(crate) term: Term,
    pub(crate) to_arg_map: Vec<Option<usize>>
}
impl Assertion {
    #[inline]
    pub(crate) fn new(term: Term) -> Assertion {
        Self { term, to_arg_map: vec![] }
    }
    #[inline]
    pub(crate) fn is_negation(&self) -> bool {
        self.term.is_negation
    }
}

/// Function
#[derive(Clone, Eq, Hash, PartialEq)]
pub struct Function {
    pub(crate) term: Term,
    pub(crate) conditions: Vec<Condition>,
    pub(crate) assertions: Vec<Assertion>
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
    #[inline]
    pub(crate) fn is_match(&self, other: &Self) -> bool {
        self.term.name == other.term.name && self.term.arguments.len() == other.term.arguments.len()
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
        let mut current_arguments = self.conditions[0].term.arguments.clone();
        let mut next_arguments = self.conditions[0].term.arguments.clone();
        // generate merge_map
        for cx in 1..self.conditions.len() {
            let current_condition = &self.conditions[cx];
            let mut merge_map: Vec<Option<usize>> = vec![];
            for arg in &current_condition.term.arguments {
                merge_map.push(current_arguments.iter().position(|a| a == arg));
                // for negations, include in next argument only if it wasn't there.
                if !self.conditions[cx].is_negation() {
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
            current_arguments = next_arguments.clone();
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
    pub(crate) actions: FunctionList,
    pub(crate) entities: FunctionList
}
impl FactBase {
    #[inline]
    pub(crate) fn new() -> FactBase {
        Self { facts:FunctionList::new(), inferences:FunctionList::new(), actions:FunctionList::new(), entities:FunctionList::new()}
    }



    /// get_domain: returns a vector of permissible argument values for the variable from corresponding entity definition.
    fn get_domain(&self, var: &Argument) -> Option<Vec<Argument>> {
        if let Some(ix) = self.entities.list.iter().position(|f|f.term.name == var.name) {
            Some(self.entities.list[ix].term.arguments.clone())
        } else {
            None
        }
    }


    /// expand_self_inferences: evaluate all self-inferences, add the resulting facts and remove the inferences from the factbase.
    /// generates any missing assertions for affected facts.
    fn expand_self_inferences(&mut self) -> Result<(), String> {
        let mut new_inferences = FunctionList::new();
        for inference in &self.inferences.list {
            let mut mode = Mode::new();
            if inference.conditions.len() == 1 && inference.term.name == inference.conditions[0].term.name {
                let qr = eval_inference(&inference, &inference, &self.facts, &self.inferences, &self.actions, & mut mode)?;
                if qr.status {
                    for valtuple in qr.values {
                        for condition in &inference.conditions {
                            let arguments = condition.term.arguments.iter().enumerate().map(|(ax, _arg)| Argument::new(valtuple[ax], false)).collect();
                            let fact = Function::new(Term::new(condition.term.name, false, arguments));
                            // println!("adding fact: {}", fact);
                            self.facts.add(fact);
                        }
                    }
                }
            } else {
                new_inferences.add(inference.to_owned());
            }
        }
        self.inferences = new_inferences;
        Ok(())
    }


    /// normalize: re-state the fact base without self-references.
    pub (crate) fn normalize(&mut self) -> Result <(), String> {
        self.expand_self_inferences()
    }


    /// negation_normalize: re-state factbase with positive equivalents for negated conditions
    // Restate negated conditions and generate associated inverted facts and self-referencing conditions
    // e.g., !locked() condition becomes not_locked() condition and generates all not_locked() facts.
    // Restate negated assertions and generate corresponding inverted assertions
    // e.g., locked() assertion generates not_locked() de-assert
    // e.g., !locked() de-assert generates not_locked() assert
    pub (crate) fn negation_normalize(&mut self) -> Result <(), String> {
        let mut fact_todo: Vec<Term> = vec![]; // collects the facts that must be added later.
        let mut self_inferences = vec![]; // records self-referring inferences.
        // closure to invert a condition and add to the fact to do list.
        let mut invert = |condition: &mut Condition| {
            if condition.is_negation() {
                fact_todo.push(condition.term.clone());
                condition.term.name = ("^".to_owned() + &condition.term.name.to_string()).into();
                condition.term.is_negation = false;
            }
        };
        // process inferences
        for inference in &mut self.inferences.list {
            // add inversions for all self-referencing inferences ... could be overkill but so be it.
            if inference.conditions.len() == 1 && inference.term.name == inference.conditions[0].term.name {
                let mut new_inference = inference.clone();
                let name = ("^".to_owned() + &inference.term.name.to_string()).into();
                new_inference.term.name = name;
                new_inference.conditions[0].term.name = name;
                new_inference.normalize()?;
                self_inferences.push(new_inference);
            } else {
                // otherwise, deal with any negated conditions in the inference.
                for condition in &mut inference.conditions {
                    invert(condition);
                }
            inference.normalize()?;
            }
        }
        self.inferences.list.append(&mut self_inferences.clone());

        // process actions
        for action in self.actions.list.iter_mut() {
            // invert the action's conditions as needed
            for condition in action.conditions.iter_mut() {
                invert(condition);
            }
        }
        fact_todo.sort();
        fact_todo.dedup();

        for action in self.actions.list.iter_mut(){
            // invert assertions as well ...
            let mut new_assertions: Vec<Assertion> = vec![];
            let assertions_todo = action.assertions.iter()
                .filter(|a|fact_todo.contains(&a.term));
            for assertion in assertions_todo {
                let name: Symbol = ("^".to_owned() + &assertion.term.name.to_string()).into();
                let mut new_assert: Assertion;
                if assertion.is_negation() {
                    new_assert = Assertion::new(Term::new(name, false, assertion.term.arguments.clone()));
                } else {
                    new_assert = Assertion::new(Term::new(name, true, assertion.term.arguments.clone()));
                    // for assertions that refer to self-referencing inferenes ... add in the referred condition as well.
                    if let Some(ix) = self_inferences.iter()
                        .position(|inference| inference.term.name == new_assert.term.name) {
                        new_assertions.push(new_assert.clone());
                        new_assert.term.arguments = self_inferences[ix].conditions[0].term.arguments.clone();
                    }
                }
                new_assertions.push(new_assert);
            }
            action.assertions.append(&mut new_assertions);
            action.normalize()?;
        }

        // add inverted facts in the fact_todo list ...
        for term in fact_todo {
            // get all existing facts for this term that are in the factbase
            let existing_facts: HashSet<Vec<Argument>> = {
                let mut set :HashSet<Vec<Argument>> = Default::default();
                for f in &self.facts.list {
                    if f.term.name == term.name { set.insert(f.term.arguments.clone()); }
                } set };
            // get domains for each argument in the term
            let domains: Vec<Vec<Argument>> = term.arguments.iter()
                .map(|x| self.get_domain(x)
                .ok_or(format!("Unable to find entity definition for variable \"{}\"", x)))
                .collect::<Result<Vec<_>, String>>()?;
            // generate all possible variants of arguments
            for args in domains.into_iter().multi_cartesian_product() {
                // add an inverted fact for each variant provided it's not already in the factbase
                if let None = existing_facts.get(&args) {
                    let name = ("^".to_owned() + &term.name.to_string()).into();
                    let f = Function::new(Term::new(name, false, args));
                    self.facts.list.push(f);
                }
            }
        }
        Ok(())
    }


    /// generate_fluents: return a list containing all possible fluents base on Entity definitions. Assumes normalized factbase.
    pub (crate) fn generate_fluents(&mut self) -> Result <HashSet<Term>, String> {
        let mut fact_todo: HashSet<Term> = HashSet::new(); // collects the facts that must be added later.
        let mut inference_list: Vec<Term> = vec![]; // collects the facts that must be added later.
        let mut fluents: HashSet<Term> = HashSet::new();
        // process inferences
        for inference in &mut self.inferences.list {
            if inference.conditions.len() == 1 && inference.term.name == inference.conditions[0].term.name {
                return Err(format!("Found self-referencing inference \"{}\" when generating fluents. \
                Did you forget to normalize the fact base?.", inference.term))
            } else {
                inference_list.push(inference.term.clone());
                for condition in &mut inference.conditions {
                    fact_todo.insert(condition.term.clone());
                }
            }
        }

        // process actions
        for action in self.actions.list.iter() {
            for condition in action.conditions.iter() {
                if !inference_list.contains(&condition.term) {
                    fact_todo.insert(condition.term.clone());
                }
            }
        }

        for term in fact_todo {
            if term.arguments.len() == 0 {
                fluents.insert(term);
            } else {
                // get domains for each argument in the term
                let domains: Vec<Vec<Argument>> = term.arguments.iter()
                    .map(|x| self.get_domain(x)
                        .ok_or(format!("Unable to find entity definition for variable \"{}\"", x)))
                    .collect::<Result<Vec<_>, String>>()?;
                // generate all possible variants of arguments
                for args in domains.into_iter().multi_cartesian_product() {
                    let t = Term::new(term.name, false, args);
                    fluents.insert(t);
                }
            }
        }
        Ok(fluents)
    }


    /// relax: return a relaxed version of the factbase.
    // relaxed fact base removes all deasserts,
    // and guarantees heads of inferences and actions contain all variables that appear in conditions
    pub (crate) fn relax(&mut self) -> Result <(), String> {
        fn validate_condition(term: &Term, list: &Vec<Condition>) -> Result <(), String> {
            for item in list {
                for (ax, arg) in item.to_arg_map.iter().enumerate() {
                    if let None = arg {
                        return Err(format!("Action \"{}\" is must contain all arguments in scope. Missing \"{}\".",
                                term, item.term.arguments[ax]));
                    }
                }
            }
            Ok(())
        }
        fn validate_assertion(term: &Term, list: &Vec<Assertion>) -> Result <(), String> {
            for item in list {
                for (ax, arg) in item.to_arg_map.iter().enumerate() {
                    if let None = arg {
                        return Err(format!("Action \"{}\" is must contain all arguments in scope. Missing \"{}\".",
                                term, item.term.arguments[ax]));
                    }
                }
            }
            Ok(())
        }
        // process actions
        for action in &mut self.actions.list {
            // remove all de-asserts
            let mut new_asserts: Vec<Assertion> = vec![];
            for assertion in &action.assertions {
                if !assertion.is_negation() {
                    new_asserts.push(assertion.clone());
                }
            }
            action.assertions = new_asserts;
            action.normalize()?;
            // Check that actions and inferences include all scoped variables
            validate_condition(&action.term, &action.conditions)?;
            validate_assertion(&action.term, &action.assertions)?;
        }
        // process inferences
        for inference in &self.inferences.list {
            validate_condition(&inference.term, &inference.conditions)?;
        }
    Ok(())
    }
}
impl fmt::Display for FactBase {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.entities).unwrap();
        write!(f, "{}", self.facts).unwrap();
        write!(f, "{}", self.inferences).unwrap();
        write!(f, "{}", self.actions)
    }
}