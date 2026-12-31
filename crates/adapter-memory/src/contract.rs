//! The contract test that every [`HouseholdStore`] must pass.

use application::{HouseholdStore, PersonAdded};
use domain::{Cents, Expense, ExpenseId, Name, NewExpense, Person, PersonId, Timestamp, Uuid};

/// Panics when a store breaks the contract. `empty` opens a new, empty store.
pub fn check<S: HouseholdStore>(empty: impl Fn() -> S) {
    people_are_sorted_by_name(&empty());
    names_and_ids_are_unique(&empty());
    expenses_are_sorted_newest_first(&empty());
    an_expense_id_is_unique(&empty());
    an_expense_with_an_unknown_person_is_not_stored(&empty());
    an_expense_can_be_removed(&empty());
}

pub fn person(id: u128, name: &str) -> Person {
    Person {
        id: PersonId(Uuid(id)),
        name: Name::new(name).unwrap(),
    }
}

/// An expense that person 1 paid.
pub fn expense(id: u128, added_at: i64, shared_by: &[u128]) -> Expense {
    let new = NewExpense {
        id: ExpenseId(Uuid(id)),
        what: format!("Expense {id}"),
        cents: Cents(1_234),
        paid_by: PersonId(Uuid(1)),
        shared_by: shared_by.iter().map(|&id| PersonId(Uuid(id))).collect(),
    };
    Expense::new(new, Timestamp(added_at)).unwrap()
}

fn add_people(store: &impl HouseholdStore) {
    for person in [person(1, "Anna"), person(2, "Ben")] {
        assert_eq!(store.add_person(&person).unwrap(), PersonAdded::Added);
    }
}

fn people_are_sorted_by_name(store: &impl HouseholdStore) {
    let (umlaut, ben, anna) = (
        person(1, "\u{c4}nne"),
        person(u128::MAX, "ben"),
        person(3, "Anna"),
    );
    for person in [&umlaut, &ben, &anna] {
        assert_eq!(store.add_person(person).unwrap(), PersonAdded::Added);
    }
    let expected = [anna, ben, umlaut];
    assert_eq!(store.people().unwrap(), expected);
    assert_eq!(store.records().unwrap().people, expected);
}

fn names_and_ids_are_unique(store: &impl HouseholdStore) {
    let first = person(1, "J\u{fc}rgen");
    store.add_person(&first).unwrap();
    let same_name = person(2, "J\u{dc}RGEN");
    assert_eq!(
        store.add_person(&same_name).unwrap(),
        PersonAdded::NameTaken
    );
    assert_eq!(
        store.add_person(&person(1, "Ben")).unwrap(),
        PersonAdded::IdTaken(first.clone())
    );
    // When both are taken, the store reports the id.
    assert_eq!(
        store.add_person(&first).unwrap(),
        PersonAdded::IdTaken(first.clone())
    );
    assert_eq!(store.people().unwrap(), [first]);
}

fn expenses_are_sorted_newest_first(store: &impl HouseholdStore) {
    add_people(store);
    let (old, new, same_time) = (
        expense(9, 10, &[1]),
        expense(1, 20, &[2, 1]),
        expense(2, 20, &[2]),
    );
    for expense in [&new, &old, &same_time] {
        assert_eq!(store.add_expense(expense).unwrap(), None);
    }
    assert_eq!(store.records().unwrap().expenses, [same_time, new, old]);
}

fn an_expense_id_is_unique(store: &impl HouseholdStore) {
    add_people(store);
    let first = expense(1, 10, &[1, 2]);
    assert_eq!(store.add_expense(&first).unwrap(), None);
    assert_eq!(
        store.add_expense(&expense(1, 20, &[1])).unwrap(),
        Some(first.clone())
    );
    assert_eq!(store.records().unwrap().expenses, [first]);
}

fn an_expense_with_an_unknown_person_is_not_stored(store: &impl HouseholdStore) {
    add_people(store);
    store.add_expense(&expense(1, 10, &[1, 9])).unwrap_err();
    assert!(store.records().unwrap().expenses.is_empty());
}

fn an_expense_can_be_removed(store: &impl HouseholdStore) {
    add_people(store);
    let (kept, removed) = (expense(1, 10, &[1]), expense(2, 20, &[1, 2]));
    store.add_expense(&kept).unwrap();
    store.add_expense(&removed).unwrap();
    assert!(store.remove_expense(removed.id()).unwrap());
    assert!(!store.remove_expense(removed.id()).unwrap());
    assert_eq!(store.records().unwrap().expenses, [kept]);
    // The id can be used again.
    assert_eq!(store.add_expense(&removed).unwrap(), None);
}
