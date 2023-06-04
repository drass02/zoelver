use std::collections::HashSet;
use crate::factbase::{FunctionList, Term};

type Pair = (Term, Term);

pub(crate) struct Novelty {
    fluents: HashSet<Term>,
    atoms_seen: HashSet<Term>,
    pairs_seen: HashSet<Pair>,
    n_two: bool
}

impl Novelty {
    pub(crate) fn new(seed: FunctionList, fluents: HashSet<Term>) -> Self {
        let atoms_seen: HashSet<Term> = HashSet::with_capacity(fluents.len());
        let pairs_seen: HashSet<Pair> = HashSet::with_capacity(fluents.len());
        let mut n = Self {fluents, atoms_seen, pairs_seen, n_two: false};
        let changes: Vec<Term> = seed.list.iter().map(|f| f.term.clone()).collect();
        n.digest(changes, seed);
        n
    }

    pub(crate) fn digest(&mut self, changes: Vec<Term>, nodefacts: FunctionList) -> bool {

        let mut nov = false;
        let node_state = self.assemble_node_state(nodefacts);

        for atom in changes.iter(){
            nov |= self.atoms_seen.insert(atom.clone())
        }

        if self.n_two {
            for a in changes.iter() {
                for b in node_state.iter(){
                    if self.pairs_seen.insert( (a.clone(), b.clone()) ) {
                        nov = true;
                        self.pairs_seen.insert( (b.clone(), a.clone()) );
                    }
                }
            }

        }
        nov
    }

    /// determine which fluents are true/false in the current node
    fn assemble_node_state(&self, nodefacts: FunctionList) -> Vec<Term> {

        // add true facts
        let mut nodeterms: Vec<Term> = nodefacts.list.into_iter()
            .map(|f|f.term)
            .collect();

        // determine which fluents are false in the node, add them state
        let mut false_facts: Vec<Term> = self.fluents.iter()
            .filter(|f| !nodeterms.contains(f))
            .map(|f| nterm(f))
            .collect();
        nodeterms.append(&mut false_facts);

        nodeterms
    }

    pub(crate) fn set_novelty_two(&mut self) {
        self.atoms_seen.clear();
        self.pairs_seen.clear();
        self.n_two = true;
    }

    pub(crate) fn is_novelty_two(&self) -> bool {
        self.n_two
    }
}

#[inline]
fn nterm(t: &Term) -> Term {
    Term::new(t.name.clone(), !t.is_negation(), t.arguments.clone())
}

#[inline]
/// a fluent describes a fact which could be true or false, but does not contain actual truth value
fn into_fluent(t: &Term) -> Term {
    Term::new(t.name.clone(), false, t.arguments.clone())
}
