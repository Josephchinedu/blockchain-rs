use std::collections::BTreeMap;


pub struct Pallet {
    block_number: u32,
    nonce: BTreeMap<String, u32>,
}


impl Pallet {
    pub fn new() -> Self {
        Self {
            block_number: 0,
            nonce: BTreeMap::new(),
        }
    }

    pub fn block_number(&self) -> u32 {
        self.block_number
    }

    pub fn increment_block(&mut self) {
        // crash if overflow
        self.block_number = self.block_number.checked_add(1).unwrap();
    }

    pub fn increament_nonce(&mut self, account: String) {
        let current_nonce = self.nonce.get(&account).cloned().unwrap_or(0);
        self.nonce.insert(account, current_nonce + 1);
    }

    pub fn get_nonce(&self, account: &String) -> u32 {
        *self.nonce.get(account).unwrap_or(&0)
    }

    
}