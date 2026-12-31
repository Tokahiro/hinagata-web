use adapter_memory::{MemoryStore, SteppingClock};
use application::{Error, UseCases};
use domain::{Cents, ExpenseId, Invalid, NewExpense, Payment, PersonId, Timestamp, Uuid};

const ANNA: PersonId = PersonId(Uuid(1));
const BEN: PersonId = PersonId(Uuid(2));

fn with_anna_and_ben() -> UseCases {
    let use_cases = UseCases::new(MemoryStore::default(), SteppingClock::default());
    use_cases.add_person(ANNA, "Anna").unwrap();
    use_cases.add_person(BEN, "Ben").unwrap();
    use_cases
}

fn dinner(id: u128) -> NewExpense {
    NewExpense {
        id: ExpenseId(Uuid(id)),
        what: "Dinner".to_string(),
        cents: Cents(1_001),
        paid_by: ANNA,
        shared_by: vec![ANNA, BEN],
    }
}

#[test]
fn names_are_unique_without_regard_to_case_and_ids_are_unique() {
    let use_cases = with_anna_and_ben();
    assert_eq!(use_cases.add_person(ANNA, "Anna").unwrap().id, ANNA);
    let taken = use_cases.add_person(PersonId(Uuid(3)), "ANNA");
    assert!(matches!(taken, Err(Error::NameTaken(name)) if name.as_str() == "ANNA"));
    assert!(matches!(
        use_cases.add_person(ANNA, "Clara"),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        use_cases.add_person(PersonId(Uuid(3)), " "),
        Err(Error::Invalid(Invalid::NameLength))
    ));
    assert_eq!(use_cases.people().unwrap().len(), 2);
}

#[test]
fn adding_an_expense_again_is_safe_and_other_content_is_a_conflict() {
    let use_cases = with_anna_and_ben();
    let first = use_cases.add_expense(dinner(1)).unwrap();
    let repeat = use_cases.add_expense(dinner(1)).unwrap();
    assert_eq!(repeat, first);
    let other = NewExpense {
        cents: Cents(5),
        ..dinner(1)
    };
    assert!(matches!(use_cases.add_expense(other), Err(Error::Conflict)));
    assert_eq!(use_cases.household().unwrap().expenses, [first]);
}

#[test]
fn an_expense_needs_known_people() {
    let use_cases = with_anna_and_ben();
    let stranger = PersonId(Uuid(9));
    for new in [
        NewExpense {
            paid_by: stranger,
            ..dinner(1)
        },
        NewExpense {
            shared_by: vec![ANNA, stranger],
            ..dinner(1)
        },
    ] {
        let refused = use_cases.add_expense(new);
        assert!(matches!(refused, Err(Error::PersonNotFound(id)) if id == stranger));
    }
    let invalid = use_cases.add_expense(NewExpense {
        cents: Cents(0),
        ..dinner(1)
    });
    assert!(matches!(invalid, Err(Error::Invalid(Invalid::Amount))));
    assert!(use_cases.household().unwrap().expenses.is_empty());
}

#[test]
fn removing_an_unknown_expense_is_an_error() {
    let use_cases = with_anna_and_ben();
    let id = use_cases.add_expense(dinner(1)).unwrap().id();
    use_cases.remove_expense(id).unwrap();
    assert!(
        matches!(use_cases.remove_expense(id), Err(Error::ExpenseNotFound(gone)) if gone == id)
    );
}

#[test]
fn the_household_has_expenses_balances_and_the_settlement() {
    let use_cases = with_anna_and_ben();
    use_cases.add_expense(dinner(1)).unwrap();
    use_cases.add_expense(dinner(2)).unwrap();

    let household = use_cases.household().unwrap();
    let added: Vec<_> = household
        .expenses
        .iter()
        .map(|e| (e.id().0.0, e.added_at()))
        .collect();
    assert_eq!(added, [(2, Timestamp(2)), (1, Timestamp(1))]);
    let cents: Vec<_> = household
        .balances
        .iter()
        .map(|b| (b.person, b.cents.0))
        .collect();
    assert_eq!(cents, [(ANNA, 1_000), (BEN, -1_000)]);
    assert_eq!(
        household.settlement,
        [Payment {
            from: BEN,
            to: ANNA,
            cents: Cents(1_000)
        }]
    );
}
