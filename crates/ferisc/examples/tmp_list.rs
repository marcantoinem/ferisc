fn main() { for p in [ferisc::programs::flexray::tx(6, 8), ferisc::programs::flexray::rx(6)] { println!("{} words\n{p}", p.len()); } }
