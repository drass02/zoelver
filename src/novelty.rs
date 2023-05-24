use std::collections::HashSet;
use itertools::{Itertools};
use crate::factbase::{FunctionList, Term};

type Pair = (Term, Term);

pub(crate) struct Novelty {
    fluents: HashSet<Term>,
    atoms_seen: HashSet<Term>,
    pairs_seen: HashSet<Pair>,
    n_two: bool
}

impl Novelty {
    pub(crate) fn new(capacity_atoms: usize, capacity_pairs: usize) -> Self {
        let fluents: HashSet<Term> = HashSet::with_capacity(capacity_atoms);
        let atoms_seen: HashSet<Term> = HashSet::with_capacity(capacity_atoms);
        let pairs_seen: HashSet<Pair> = HashSet::with_capacity(capacity_pairs);
        Self {fluents, atoms_seen, pairs_seen, n_two: false}
    }

    pub(crate) fn digest(&mut self, changes: Vec<Term>, nodefacts: FunctionList) -> bool {
        // todo: still doesnt work with no op fact base. see f1, f2 files
        // the order of operations in this function is EXTREMELY sensitive
        // if you're going to refactor you MUST consider the exact state of each set
        // at the time of iteration

        let mut nov = false;
        self.update_fluents(&changes);
        // when a fact X is brand new, its negation was true up until now
        // so we've seen !X and (!X, Y) where Y is a seen fact.
        // this must be done BEFORE adding the current state to atoms_seen,
        // otherwise we get pairs like (!X, X), and other mixing of history and current state
        for term in changes.iter(){
            if !self.atoms_seen.contains(term){
                // pairs have to be done first, otherwise we get (!X, !X) as a seen pair.
                // in general I'm avoiding keeping duplicate pairs, eg. (a,a)
                if self.n_two{
                    let npairs: Vec<(&&Term, &Term)> = self.atoms_seen.iter()
                        .map(|oldfact| (&term, oldfact))
                        .collect();
                    for (a,b) in npairs {
                        self.pairs_seen.insert( (nterm(a), b.clone()) );
                        self.pairs_seen.insert( (b.clone(), nterm(a)) );
                    }
                }
                self.atoms_seen.insert(nterm(&term));
            }
        }

        for term in changes.iter() {
            nov |= self.atoms_seen.insert(term.clone());
        }

        if self.n_two {
            let node_state = self.assemble_node_state(nodefacts);
            // println!("Node state: {}", node_state.iter().format(", "));
            let pairs = changes.into_iter()
                .cartesian_product(node_state.clone().into_iter())//todo remove clone
                .filter(|(a, b)| a != b);

            for (a,b) in pairs{
                // determine novelty. make sure to insert both directions since "new" atom is always on the left
                let pnov = self.pairs_seen.insert((a.clone(), b.clone()));

                if pnov && !nov{
                    println!("Novel pair: ({}, {})", a,b);
                }
                nov |= self.pairs_seen.insert((b,a));
            }
            // other additions to pairs_seen ... prunes terms pairing with themselves.
            // let self_pairs =
            //     changes.clone().into_iter()
            //         .cartesian_product(changes.clone())
            //         .map(|(t, f) | (t, f));
            // for (a, b) in self_pairs {
            //     self.pairs_seen.insert( (a.clone(), b.clone()));
            //     self.pairs_seen.insert( (nterm(&a), nterm(&b)));
            //     self.pairs_seen.insert( (a.clone(), nterm(&b)));
            //     self.pairs_seen.insert( (nterm(&a), b.clone()));
            // }

        }
        nov
    }

    /// determine which fluents are true/false in the current node
    fn assemble_node_state(&self, nodefacts: FunctionList) -> Vec<Term> {
        // extract terms from functions and discard static terms (eg. corridor)
        for f in nodefacts.list.iter(){
            // println!("{}", f);
        }
        let mut nodeterms: Vec<Term> = nodefacts.list.into_iter()
            .map(|f|f.term)
            .filter(|t| self.fluents.contains(t))
            .collect();
        // println!("{}", nodeterms.iter().format(", "));

        // determine which fluents are false in the node, add them state
        let mut false_facts: Vec<Term> = self.fluents.iter()
            .filter(|f| !nodeterms.contains(f))
            .map(|f| nterm(f))
            .collect();
        nodeterms.append(&mut false_facts);
        // println!("{}", nodeterms.iter().format(", "));

        nodeterms
    }

    pub(crate) fn set_novelty_two(&mut self) {
        self.atoms_seen.clear();
        self.pairs_seen.clear();
        self.fluents.clear();
        self.n_two = true;
    }

    pub(crate) fn is_novelty_two(&self) -> bool {
        self.n_two
    }

    fn update_fluents(&mut self, changes: &Vec<Term>) {
        let new_fluents = changes.iter().map(|t|into_fluent(t));
        for fluent in new_fluents{
            self.fluents.insert(fluent);
        }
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
