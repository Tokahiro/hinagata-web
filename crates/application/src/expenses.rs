use domain::{Expense, ExpenseId, NewExpense};

use crate::{Error, UseCases};

impl UseCases {
    /// The caller chooses the id, so it can safely retry: the same content returns the stored
    /// expense, other content is a conflict.
    pub fn add_expense(&self, new: NewExpense) -> Result<Expense, Error> {
        let expense = Expense::new(new, self.clock.now())?;
        // People cannot be removed, so this check still holds when the store writes.
        let people = self.store.people()?;
        let named = std::iter::once(expense.paid_by()).chain(expense.shared_by().iter().copied());
        for id in named {
            if !people.iter().any(|person| person.id == id) {
                return Err(Error::PersonNotFound(id));
            }
        }
        match self.store.add_expense(&expense)? {
            None => Ok(expense),
            Some(stored) if stored.same_content(&expense) => Ok(stored),
            Some(_) => Err(Error::Conflict),
        }
    }

    pub fn remove_expense(&self, id: ExpenseId) -> Result<(), Error> {
        if self.store.remove_expense(id)? {
            Ok(())
        } else {
            Err(Error::ExpenseNotFound(id))
        }
    }
}
