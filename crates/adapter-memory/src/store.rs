use std::cmp::Reverse;
use std::sync::{Mutex, MutexGuard, PoisonError};

use application::{HouseholdStore, PersonAdded, Records, StoreError};
use domain::{Expense, ExpenseId, Person};

#[derive(Debug)]
pub struct MemoryStore(Mutex<Records>);

impl Default for MemoryStore {
    fn default() -> Self {
        Self(Mutex::new(Records {
            people: Vec::new(),
            expenses: Vec::new(),
        }))
    }
}

impl MemoryStore {
    fn lock(&self) -> MutexGuard<'_, Records> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl HouseholdStore for MemoryStore {
    fn people(&self) -> Result<Vec<Person>, StoreError> {
        Ok(self.lock().people.clone())
    }

    fn add_person(&self, person: &Person) -> Result<PersonAdded, StoreError> {
        let people = &mut self.lock().people;
        if let Some(stored) = people.iter().find(|other| other.id == person.id) {
            return Ok(PersonAdded::IdTaken(stored.clone()));
        }
        if people
            .iter()
            .any(|other| other.name.key() == person.name.key())
        {
            return Ok(PersonAdded::NameTaken);
        }
        people.push(person.clone());
        people.sort_by_key(|person| person.name.key());
        Ok(PersonAdded::Added)
    }

    fn records(&self) -> Result<Records, StoreError> {
        Ok(self.lock().clone())
    }

    fn add_expense(&self, expense: &Expense) -> Result<Option<Expense>, StoreError> {
        let records = &mut *self.lock();
        if let Some(stored) = records
            .expenses
            .iter()
            .find(|other| other.id() == expense.id())
        {
            return Ok(Some(stored.clone()));
        }
        let known = |id| records.people.iter().any(|person| person.id == id);
        if !known(expense.paid_by()) || !expense.shared_by().iter().copied().all(known) {
            return Err(StoreError::new(
                "the expense names a person who is not in the store",
            ));
        }
        records.expenses.push(expense.clone());
        records
            .expenses
            .sort_by_key(|expense| Reverse((expense.added_at(), expense.id())));
        Ok(None)
    }

    fn remove_expense(&self, id: ExpenseId) -> Result<bool, StoreError> {
        let expenses = &mut self.lock().expenses;
        let before = expenses.len();
        expenses.retain(|expense| expense.id() != id);
        Ok(expenses.len() < before)
    }
}
