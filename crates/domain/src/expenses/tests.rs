use crate::{Cents, Expense, ExpenseId, Invalid, NewExpense, PersonId, Timestamp, Uuid};

use super::split;

fn person(number: u128) -> PersonId {
    PersonId(Uuid(number))
}

fn dinner() -> NewExpense {
    NewExpense {
        id: ExpenseId(Uuid(1)),
        what: " Dinner ".to_string(),
        cents: Cents(1_000),
        paid_by: person(1),
        shared_by: vec![person(3), person(1), person(2)],
    }
}

fn checked(new: NewExpense) -> Result<Expense, Invalid> {
    Expense::new(new, Timestamp(5))
}

#[test]
fn an_expense_is_trimmed_and_its_sharers_are_sorted() {
    let expense = checked(dinner()).unwrap();
    assert_eq!(expense.what(), "Dinner");
    assert_eq!(expense.shared_by(), [person(1), person(2), person(3)]);
    assert_eq!(expense.added_at(), Timestamp(5));
}

#[test]
fn invalid_expenses_are_rejected() {
    let what = |what: String| NewExpense { what, ..dinner() };
    let cents = |cents| NewExpense {
        cents: Cents(cents),
        ..dinner()
    };
    let shared_by = |shared_by| NewExpense {
        shared_by,
        ..dinner()
    };
    for good in [
        what("x".repeat(80)),
        cents(1),
        cents(100_000_000),
        // The payer does not have to share.
        shared_by(vec![person(9)]),
    ] {
        assert!(checked(good.clone()).is_ok(), "{good:?}");
    }
    for (bad, error) in [
        (what("  ".to_string()), Invalid::WhatLength),
        (what("x".repeat(81)), Invalid::WhatLength),
        (what("a\tb".to_string()), Invalid::WhatCharacter),
        (cents(-1), Invalid::Amount),
        (cents(0), Invalid::Amount),
        (cents(100_000_001), Invalid::Amount),
        (shared_by(vec![]), Invalid::NobodyShares),
        (
            shared_by(vec![person(2), person(1), person(2)]),
            Invalid::SharesTwice(person(2)),
        ),
    ] {
        assert_eq!(checked(bad.clone()), Err(error), "{bad:?}");
    }
}

#[test]
fn same_content_ignores_the_time_and_the_order_of_the_sharers() {
    let first = checked(dinner()).unwrap();
    let shared_by = vec![person(1), person(2), person(3)];
    let repeat = Expense::new(
        NewExpense {
            shared_by,
            ..dinner()
        },
        Timestamp(9),
    )
    .unwrap();
    assert!(first.same_content(&repeat));

    for other in [
        NewExpense {
            what: "Lunch".to_string(),
            ..dinner()
        },
        NewExpense {
            cents: Cents(1_001),
            ..dinner()
        },
        NewExpense {
            paid_by: person(2),
            ..dinner()
        },
        NewExpense {
            shared_by: vec![person(1)],
            ..dinner()
        },
    ] {
        assert!(
            !first.same_content(&checked(other.clone()).unwrap()),
            "{other:?}"
        );
    }
}

#[test]
fn shares_add_up_and_differ_by_at_most_one_cent() {
    let shares: Vec<_> = checked(dinner()).unwrap().shares().collect();
    assert_eq!(
        shares,
        [
            (person(1), Cents(334)),
            (person(2), Cents(333)),
            (person(3), Cents(333))
        ]
    );
    for cents in [1, 2, 3, 99, 100, 101, 1_000, 99_999_999, 100_000_000] {
        for parts in 1..=12 {
            let shares: Vec<_> = split(Cents(cents), parts).collect();
            assert_eq!(shares.len(), parts);
            assert_eq!(shares.iter().map(|share| share.0).sum::<i64>(), cents);
            assert!(shares[0].0 - shares[parts - 1].0 <= 1, "{cents} in {parts}");
        }
    }
}
