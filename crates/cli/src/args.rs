use clap::{Parser, Subcommand};
use domain::{Cents, ExpenseId, Invalid};

use crate::amount;

const HELP: &str = "\
Exit codes:
  0  done
  1  the configuration is wrong, or the data cannot be read or written
  2  the command or a value in it is wrong
  3  there is no such person or expense
  4  the name is taken, or the id is in use for another expense

Environment:
  DATA_DIR  the folder for the data [default: expenses in the user's data folder,
            such as ~/.local/share]
  CURRENCY  the currency of all amounts [default: EUR]
  DATABASE_URL
            the URL of a PostgreSQL database, used instead of DATA_DIR. Only in a program built
            with --features postgres";

/// Shared household expenses: who paid, and who owes whom.
#[derive(Parser)]
#[command(name = "expenses", version, after_help = HELP)]
pub(crate) struct Cli {
    /// Print the result as JSON, with amounts in cents.
    #[arg(long, global = true)]
    pub(crate) json: bool,
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Add or list the people of the household.
    #[command(subcommand)]
    Person(PersonCommand),
    /// Add an expense.
    Add(NewExpense),
    /// List the expenses, the newest first.
    List,
    /// Remove an expense.
    Remove {
        /// The id that `list` shows.
        #[arg(value_parser = expense_id)]
        id: ExpenseId,
    },
    /// Show what each person paid minus their shares.
    Balances,
    /// Show the payments that settle all balances.
    Settle,
}

#[derive(Subcommand)]
pub(crate) enum PersonCommand {
    Add { name: String },
    List,
}

#[derive(clap::Args)]
pub(crate) struct NewExpense {
    /// What the money went to.
    pub(crate) what: String,
    /// Such as 12.50 or 12,50.
    #[arg(value_parser = amount::parse)]
    pub(crate) amount: Cents,
    /// The name of the person who paid.
    #[arg(long, value_name = "NAME")]
    pub(crate) paid_by: String,
    /// The name of a person who shares it; repeat it for each person [default: everyone]
    #[arg(long, value_name = "NAME")]
    pub(crate) shared_by: Vec<String>,
    /// A UUID for the expense, so that a script can safely retry the command.
    #[arg(long, value_name = "UUID", value_parser = expense_id)]
    pub(crate) id: Option<ExpenseId>,
}

fn expense_id(text: &str) -> Result<ExpenseId, Invalid> {
    text.parse().map(ExpenseId)
}
