use std::cmp::Ordering;
use std::fmt::{Debug, Display, Formatter, Result as FmtResult};
use symbol::{Symbol as AddrSym};

#[derive(Clone, Copy, Eq, Hash, Debug)]
pub(crate) struct Symbol{
    sym: AddrSym,
}

impl Symbol{
    fn as_str(&self) -> &'static str{
        self.sym.as_str()
    }
}

impl Display for Symbol {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        Display::fmt(&self.sym, f)
    }
}

impl<S: AsRef<str>> From<S> for Symbol {
    fn from(s: S) -> Symbol {
        let sym = AddrSym::from(s);
        Symbol {sym}
    }
}

impl Ord for Symbol {
    /// Compare underlying strings.
    fn cmp(&self, other: &Self) -> Ordering{
        if self.sym == other.sym{
            Ordering::Equal
        } else {
            let s1 = self.as_str();
            let s2 = other.as_str();
            str::cmp(s1,s2)
        }
    }
}

impl PartialEq for Symbol {
    /// Check equality of addresses
    fn eq(&self, other: &Self) -> bool {
        self.sym == other.sym
    }
}

impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}