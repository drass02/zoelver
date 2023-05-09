use std::collections::HashSet;
use itertools::Itertools;
use crate::factbase::{FunctionList, Term};

type Atom = Term;
type Pair = (Atom, Atom);

pub(crate) struct Novelty {
    atoms_seen: HashSet<Atom>,
    pairs_seen: HashSet<Pair>,
    n_two: bool
}

impl Novelty{
    pub(crate) fn new(capacity_atoms: usize, capacity_pairs: usize) -> Self{
        let atoms_seen = HashSet::with_capacity(capacity_atoms);
        let pairs_seen = HashSet::with_capacity(capacity_pairs);
        Self {atoms_seen, pairs_seen, n_two: false}
    }

    pub(crate) fn digest(&mut self, changes: Vec<Term>, nodefacts: FunctionList) -> bool{
        fn nterm(t: &Term) -> Term{
            Term::new(t.name.clone(), !t.is_negation(), t.arguments.clone())
        }
        let mut nov = false;

        for term in changes.clone(){
            if !term.is_negation(){
                // when something is made true, it used to be false.
                // we do this to avoid computing all "not" facts on startup
                self.atoms_seen.insert(nterm(&term));
            }
            nov |= self.atoms_seen.insert(term);
        }

       if self.n_two{
            let pairs =
                changes.into_iter()
                    .cartesian_product(nodefacts.list)
                    .map(|(t, f) | (t, f.term));

            for (a,b) in pairs{
                // presumably not-fact pair should have been seen before?
                // todo: decide if this is needed
                self.pairs_seen.insert((nterm(&a), b.clone()) );
                self.pairs_seen.insert( (b.clone(), nterm(&a)));

                // determine novelty
                let fwd_is_nov = self.pairs_seen.insert((a.clone(), b.clone()));
                let rev_is_nov = self.pairs_seen.insert((b,a));
                nov |= fwd_is_nov | rev_is_nov;
            }
        }
        // println!("atoms = {}, pairs = {}, ", self.atoms_seen.len(), self.pairs_seen.len());
        nov
    }

    pub(crate) fn set_novelty_two(&mut self){
        self.atoms_seen.clear();
        self.pairs_seen.clear();
        self.n_two = true;
    }

    pub(crate) fn is_novelty_two(&self) -> bool {
        self.n_two
    }
}