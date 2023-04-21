// FactBase Definitions

use std::fmt;
use std::fmt::Formatter;
use symbol::Symbol;

// Testing
pub fn init(factbase: &mut FactBase) {
    let a1 = Argument::new("a1".into(), false);
    let b1 = Argument::new("b1".into(), false);
    let b2 = Argument::new("b2".into(), false);
    let b3 = Argument::new("b3".into(), false);
    let name = "corridor".into();
    let f1 = Function::new(Term::new(name, false, vec![a1, b1]));
    let b1 = Argument::new("b1".into(), false);
    let f2 = Function::new(Term::new(name, false, vec![b1, b2]));
    let b2 = Argument::new("b2".into(), false);
    let f3 = Function::new(Term::new(name, false, vec![b2, b3]));
    let t1 = Term::new("hero_at".into(), false, vec![Argument::new("a1".into(), false)]);
    factbase.facts.add(f1);
    factbase.facts.add(Function::new(t1));
    factbase.inferences.add(f2);
    factbase.actions.add(f3);
}

struct Argument {
    name: Symbol,
    is_literal: bool,
}
impl Argument {
    fn new(name:Symbol, is_literal: bool) -> Argument {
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
struct Term {
    name: Symbol,
    is_negation: bool,
    arguments: Vec<Argument>,
}
impl Term {
    fn new(name: Symbol, is_negation: bool, arguments: Vec<Argument>) -> Term {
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

struct Condition {
    term: Term,
    is_negation: bool,
    from_arg_map: Vec<u8>,
    to_arg_map: Vec<u8>,
    marge_map: Vec<u8>
}
// impl Condition {
//     fn is_negation(&self) -> bool{
//         self.is_negation
//     }
// }
struct Assertion {
    term: Term,
    is_negation: bool,
    to_arg_map: Vec<u8>
}
struct Function {
    term: Term,
    conditions: Vec<Condition>,
    assertions: Vec<Assertion>
}
impl Function {
    fn new(term:Term) -> Function {
        Self {term, conditions: vec![], assertions: vec![] }
    }
    // fn is_fact(&self) -> bool {
    //     self.conditions.len() == 0
    // }
    // fn is_inference(&self) -> bool {
    //     self.conditions.len() > 0
    // }
    // fn is_multi_inference(&self) -> bool {
    //     self.conditions.len() > 1
    // }
    // fn is_action(&self) -> bool {
    //     self.assertions.len() != 0
    // }
}
impl fmt::Display for Function {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.term).unwrap();
        if self.conditions.len() > 0 {
            write!(f, ":").unwrap();
            for c in self.conditions.iter().take(1) {
                write!(f, "{}", c.term).unwrap();
            }
            for c in self.conditions.iter().skip(1) {
                write!(f, ", {}", c.term).unwrap();
            }
        }
        if self.assertions.len() > 0 {
            write!(f, "/n    > ").unwrap();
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
struct FunctionList {
    list: Vec<Function>
}
impl FunctionList {
    fn new() -> FunctionList { Self { list: vec![] } }
    fn add(&mut self, function: Function) {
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

pub struct FactBase {
    facts: FunctionList,
    inferences: FunctionList,
    actions: FunctionList
}
impl FactBase {
    pub(crate) fn new() -> FactBase {
        Self { facts:FunctionList::new(), inferences:FunctionList::new(), actions:FunctionList::new() }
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


