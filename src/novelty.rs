use std::collections::HashSet;
use itertools::Itertools;
use crate::factbase::{FunctionList, Term};

type Pair = (Term, Term);

pub(crate) struct Novelty {
    atoms_seen: HashSet<Term>,
    pairs_seen: HashSet<Pair>,
    n_two: bool
}

impl Novelty{
    pub(crate) fn new(capacity_atoms: usize, capacity_pairs: usize) -> Self {
        let atoms_seen = HashSet::with_capacity(capacity_atoms);
        let pairs_seen = HashSet::with_capacity(capacity_pairs);
        Self {atoms_seen, pairs_seen, n_two: false}
    }

    #[inline]
    /// check if negated fact is new
    fn negation_is_new(&self, t: &mut Term) -> bool {
        t.is_negation = !t.is_negation;
        let is_new = !self.atoms_seen.contains(&t);
        t.is_negation = !t.is_negation;
        is_new
    }

    pub(crate) fn digest(&mut self, mut changes: Vec<Term>, nodefacts: FunctionList) -> bool {
        #[inline]
        fn nterm(t: &Term) -> Term{
            Term::new(t.name.clone(), !t.is_negation(), t.arguments.clone())
        }
        println!("Changes: {}", changes.iter().format(", "));
        let mut nov = false;
        if !self.n_two {
            for term in changes.iter_mut() {
                if self.negation_is_new( term) {
                    self.atoms_seen.insert(nterm(&term));
                }
                nov |= self.atoms_seen.insert(term.clone());
            }
        } else {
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
                let rev_is_nov = self.pairs_seen.insert((b.clone(),a.clone()));

                nov |= fwd_is_nov | rev_is_nov;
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

    pub(crate) fn set_novelty_two(&mut self){
        self.atoms_seen.clear();
        self.pairs_seen.clear();
        self.n_two = true;
    }

    pub(crate) fn is_novelty_two(&self) -> bool {
        self.n_two
    }
}