CREATE TABLE person (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    -- The name without regard to case, made by the program. "C" sorts by the bytes, as the program
    -- does. Without it the order depends on the locale of the server.
    name_key TEXT COLLATE "C" NOT NULL UNIQUE
);

CREATE TABLE expense (
    id UUID PRIMARY KEY,
    what TEXT NOT NULL,
    cents BIGINT NOT NULL,
    paid_by UUID NOT NULL REFERENCES person (id),
    -- Milliseconds since 1970-01-01T00:00:00Z.
    added_at BIGINT NOT NULL
);

CREATE TABLE expense_share (
    expense UUID NOT NULL REFERENCES expense (id) ON DELETE CASCADE,
    person UUID NOT NULL REFERENCES person (id),
    PRIMARY KEY (expense, person)
);
