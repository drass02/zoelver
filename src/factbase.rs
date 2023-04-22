// FactBase Definitions

use std::fmt;
use std::fmt::Formatter;
use symbol::Symbol;

pub struct Argument {
    name: Symbol,
    is_literal: bool,
}
impl Argument {
    pub(crate) fn new(name:Symbol, is_literal: bool) -> Argument {
        Self { name, is_literal}
    }
}
impl fmt::Display for Argument {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.is_literal {
            write!(f, "=").unwrap();
        }
        write!(f, "{}", self.name)
    }
}
pub struct Term {
    name: Symbol,
    is_negation: bool,
    arguments: Vec<Argument>,
}
impl Term {
    pub(crate) fn new(name: Symbol, is_negation: bool, arguments: Vec<Argument>) -> Term {
        Self { name, is_negation, arguments }
    }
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

pub struct Condition {
    term: Term,
    is_negation: bool,
    from_arg_map: Vec<u8>,
    to_arg_map: Vec<u8>,
    marge_map: Vec<u8>
}
impl Condition {
    pub(crate) fn new(term: Term) -> Condition {
        Self {term, is_negation: false, from_arg_map: vec![], to_arg_map: vec![], marge_map: vec![] }
    }
}
pub struct Assertion {
    term: Term,
    is_negation: bool,
    to_arg_map: Vec<u8>
}
impl Assertion {
    pub(crate) fn new(term: Term) -> Assertion {
        Self { term, is_negation: false, to_arg_map: vec![] }
    }
}

pub struct Function {
    term: Term,
    pub(crate) conditions: Vec<Condition>,
    pub(crate) assertions: Vec<Assertion>
}
impl Function {
    pub(crate) fn new(term:Term) -> Function {
        Self {term, conditions: vec![], assertions: vec![] }
    }
    pub fn is_fact(&self) -> bool {
        self.conditions.len() == 0
    }
    pub fn is_inference(&self) -> bool {
        self.conditions.len() > 0
    }
    pub fn is_multi_inference(&self) -> bool {
        self.conditions.len() > 1
    }
    pub fn is_action(&self) -> bool {
        self.assertions.len() != 0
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
pub struct FunctionList {
    list: Vec<Function>
}
impl FunctionList {
    pub(crate) fn new() -> FunctionList { Self { list: vec![] } }
    pub(crate) fn add(&mut self, function: Function) {
        self.list.push(function);
    }
    pub(crate) fn clear(&mut self) {self.list.clear()}
}
impl fmt::Display for FunctionList {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for function in &self.list {
            write!(f, "{}\n", function).unwrap();
        }
        write!(f, "")
    }
}

pub struct FactBase {
    pub(crate) facts: FunctionList,
    pub(crate) inferences: FunctionList,
    pub(crate) actions: FunctionList
}
impl FactBase {
    pub(crate) fn new() -> FactBase {
        Self { facts:FunctionList::new(), inferences:FunctionList::new(), actions:FunctionList::new() }
    }
    pub(crate) fn clear(&mut self) {
        self.facts.clear();
        self.inferences.clear();
        self.actions.clear();
    }
}
impl fmt::Display for FactBase {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.facts).unwrap();
        write!(f, "{}", self.inferences).unwrap();
        write!(f, "{}", self.actions)
    }
}


// // Fact definition
// struct Fact<'a> {
//     term: &'a Term,
//     values: Vec<Symbol>,
//     valid: u8
// }
// impl<'a> Fact<'a> {
//     fn new(term: &'a Term) -> Fact { Self {term, values: vec![], valid: 0 } }
//     fn add_values(&mut self, mut value_tuple: Vec<Symbol>) {
//         if self.term.arguments.len() != value_tuple.len() {
//             !panic!("Argument number mismatch.");
//         } else {
//             self.values.append(&mut value_tuple);
//         }
//     }
// }
// impl fmt::Display for Fact {
//     fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
//         write!(f, "{}(", self.term)
//     }
// }


