
// type Symbol = i32;
// struct Bimap {
//     by_idx: Vec<String>,
//     by_key: HashMap<String, Symbol>,
// }
// impl Bimap {
//     fn new() -> Self {
//         Self { by_idx: Vec::new(), by_key: HashMap::new() }
//     }
//     fn add(&mut self, name: String) -> Symbol {
//         *self.by_key.entry(name).or_insert_with_key(|key| {
//             self.by_idx.push(key.clone());
//             (self.by_idx.len() - 1) as Symbol
//         })
//     }
//     fn get(&self, idx: Symbol) -> &String {
//         &self.by_idx[idx.abs() as usize]
//     }
// }