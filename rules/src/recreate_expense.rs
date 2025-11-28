use crate::{Amount, Error, Expense, ExpenseData, Id};

pub fn recreate_expense(data: &impl ExpenseData) -> Result<Expense, Error> {
    let id = Id::new(data.id())?;

    let amount = Amount::new(data.amount())?;

    Ok(Expense::new(id, amount))
}
