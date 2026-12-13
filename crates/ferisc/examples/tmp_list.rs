fn main() { let p = ferisc::programs::iso7816::reader(24); println!("{} words\n{p}", p.len()); }
