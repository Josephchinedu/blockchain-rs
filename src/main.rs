mod balances;
mod system;

pub struct Runtime {
    pub balances: balances::Pallet,
    pub system: system::Pallet,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            balances: balances::Pallet::new(),
            system: system::Pallet::new(),
        }
    }
}



fn main() {
    let mut runtime = Runtime::new();

    println!("Pallets initialized.");
}
