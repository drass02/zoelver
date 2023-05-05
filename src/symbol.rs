use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::fmt::{Debug, Display, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};
use symbol::{Symbol as AddrSym};


#[derive(Clone, Copy, Eq, Hash, Debug)]
pub(crate) struct Symbol{
    sym: AddrSym,
    id: u64
}

impl Display for Symbol {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        Display::fmt(&self.sym, f)
    }
}

impl<S: AsRef<str>> From<S> for Symbol {
    fn from(s: S) -> Symbol {
        let sym = AddrSym::from(s);
        let id = {
            let mut h = DefaultHasher::new();
            sym.hash(&mut h);
            h.finish()
        };
        Symbol {sym, id}
    }
}

impl Ord for Symbol {
    /// Symbols are ordered by their IDs
    fn cmp(&self, other: &Self) -> Ordering{
        self.id.cmp(&other.id)
    }
}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}