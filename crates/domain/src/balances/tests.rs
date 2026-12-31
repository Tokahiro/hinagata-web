use std::collections::BTreeMap;

use crate::{
    Balance, Cents, Expense, ExpenseId, Name, NewExpense, Payment, Person, PersonId, Timestamp,
    Uuid, balances, settlement,
};

fn id(number: u128) -> PersonId {
    PersonId(Uuid(number))
}

fn people(count: u128) -> Vec<Person> {
    (0..count)
        .map(|number| Person {
            id: id(number),
            name: Name::new(&format!("P{number}")).unwrap(),
        })
        .collect()
}

fn expense(cents: i64, paid_by: u128, shared_by: &[u128]) -> Expense {
    let new = NewExpense {
        id: ExpenseId(Uuid(0)),
        what: "x".to_string(),
        cents: Cents(cents),
        paid_by: id(paid_by),
        shared_by: shared_by.iter().copied().map(id).collect(),
    };
    Expense::new(new, Timestamp(0)).unwrap()
}

fn cents_of(balances: &[Balance]) -> Vec<i64> {
    balances.iter().map(|balance| balance.cents.0).collect()
}

fn of(cents: &[i64]) -> Vec<Balance> {
    (0..)
        .zip(cents)
        .map(|(number, &cents)| Balance {
            person: id(number),
            cents: Cents(cents),
        })
        .collect()
}

#[test]
fn a_balance_is_paid_minus_shares() {
    let expenses = [expense(1_000, 0, &[0, 1, 2]), expense(300, 1, &[2])];
    assert_eq!(
        cents_of(&balances(&people(4), &expenses)),
        [666, -33, -633, 0]
    );
}

#[test]
fn the_largest_debt_pays_the_largest_credit_first() {
    let pay = |from, to, cents| Payment {
        from: id(from),
        to: id(to),
        cents: Cents(cents),
    };
    for (cents, payments) in [
        (
            [-100, 700, -900, 300],
            vec![pay(2, 1, 700), pay(2, 3, 200), pay(0, 3, 100)],
        ),
        ([-500, 500, -500, 500], vec![pay(0, 1, 500), pay(2, 3, 500)]),
    ] {
        let mut balances = of(&cents);
        assert_eq!(settlement(&balances), payments);
        balances.reverse();
        assert_eq!(settlement(&balances), payments);
    }
}

/// A pseudo-random generator with a fixed seed.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % limit
    }
}

#[test]
fn balances_add_up_to_zero_and_the_settlement_clears_them() {
    let mut numbers = Numbers(1);
    for _ in 0..500 {
        let count = 1 + numbers.below(8);
        let people = people(u128::from(count));
        let expenses: Vec<Expense> = (0..numbers.below(20))
            .map(|_| {
                let paid_by = u128::from(numbers.below(count));
                let mut shared_by: Vec<u128> = (0..u128::from(count))
                    .filter(|_| numbers.below(2) == 0)
                    .collect();
                if shared_by.is_empty() {
                    shared_by.push(paid_by);
                }
                let cents = i64::try_from(1 + numbers.below(100_000_000)).unwrap();
                expense(cents, paid_by, &shared_by)
            })
            .collect();

        let balances = balances(&people, &expenses);
        assert_eq!(
            balances.iter().map(|balance| balance.cents.0).sum::<i64>(),
            0
        );

        let payments = settlement(&balances);
        assert!(payments.len() < people.len(), "{payments:?}");
        let mut open: BTreeMap<_, _> = balances
            .iter()
            .map(|balance| (balance.person, balance.cents))
            .collect();
        for payment in payments {
            assert!(payment.cents > Cents(0));
            *open.get_mut(&payment.from).unwrap() += payment.cents;
            *open.get_mut(&payment.to).unwrap() -= payment.cents;
        }
        assert!(open.values().all(|cents| *cents == Cents(0)), "{open:?}");
    }
}
