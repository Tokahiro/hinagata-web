CREATE TABLE person (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    -- The name without regard to case, made by the program: SQLite folds only ASCII letters.
    name_key TEXT NOT NULL UNIQUE
) STRICT, WITHOUT ROWID;

CREATE TABLE expense (
    id TEXT PRIMARY KEY,
    what TEXT NOT NULL,
    cents INTEGER NOT NULL,
    paid_by TEXT NOT NULL REFERENCES person (id),
    -- Milliseconds since 1970-01-01T00:00:00Z.
    added_at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE expense_share (
    expense TEXT NOT NULL REFERENCES expense (id) ON DELETE CASCADE,
    person TEXT NOT NULL REFERENCES person (id),
    PRIMARY KEY (expense, person)
) STRICT, WITHOUT ROWID;
