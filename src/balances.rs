use std::collections::BTreeMap;

pub struct Pallet {
    balances: BTreeMap<String, u128>,
}

impl Pallet {
    pub fn new() -> Self {
        Self {
            balances: BTreeMap::new(),
        }
    }

    pub fn set_balance(&mut self, account: String, amount: u128) {
        self.balances.insert(account.clone(), amount);
    }

    pub fn balance(&self, account: &String) -> u128 {
        *self.balances.get(account).unwrap_or(&0)
    }

    pub fn transfer(&mut self, from: String, to: String, amount: u128) -> Result<(), String> {
        let from_balance = self.balance(&from);
        let to_balance = self.balance(&to);

        let new_from_balance = from_balance.checked_sub(amount)
            .ok_or("Insufficient balance".to_string())?;
        
        let new_to_balance = to_balance.checked_add(amount)
            .ok_or("Balance overflow".to_string())?;
        
        // Update balances
        self.set_balance(from, new_from_balance);
        self.set_balance(to, new_to_balance);

        Ok(())
    }
}