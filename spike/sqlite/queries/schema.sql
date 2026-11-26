-- Normalised API-surface schema. One row per fact; ids are the snapshot's stable symbol ids.
CREATE TABLE symbol (
    id         TEXT PRIMARY KEY,
    kind       TEXT NOT NULL,
    name       TEXT NOT NULL,
    visibility TEXT NOT NULL,
    internal   INTEGER NOT NULL CHECK (internal IN (0, 1)),
    parent_id  TEXT REFERENCES symbol(id)
);
CREATE INDEX symbol_parent ON symbol(parent_id);

-- A type node: symbol id when the TypeRef resolves (target), otherwise 'ext:<text>'.
CREATE TABLE node (
    id     TEXT PRIMARY KEY,
    text   TEXT NOT NULL,
    origin TEXT NOT NULL
);
CREATE INDEX node_origin ON node(origin);

-- Top-level type a symbol mentions directly (ty, params, returns, throws, bounds, supertypes).
CREATE TABLE mention (
    from_id TEXT NOT NULL REFERENCES symbol(id),
    to_id   TEXT NOT NULL REFERENCES node(id),
    PRIMARY KEY (from_id, to_id)
);
CREATE INDEX mention_to ON mention(to_id);

-- Supertype relation (subset of mention, kept for supertype(a, b)).
CREATE TABLE supertype (
    from_id TEXT NOT NULL REFERENCES symbol(id),
    to_id   TEXT NOT NULL REFERENCES node(id),
    relation TEXT NOT NULL,
    PRIMARY KEY (from_id, to_id, relation)
);
CREATE INDEX supertype_to ON supertype(to_id);

-- A type node uses its generic arguments.
CREATE TABLE typearg (
    outer_id TEXT NOT NULL REFERENCES node(id),
    arg_id   TEXT NOT NULL REFERENCES node(id),
    PRIMARY KEY (outer_id, arg_id)
);
CREATE INDEX typearg_arg ON typearg(arg_id);

-- Derived at load time from the base tables by derive.sql, then read-only for the queries.
-- public_sym: public(id) for every symbol. edge: reach(a, b) for every direct edge.
CREATE TABLE public_sym (
    id TEXT PRIMARY KEY
);
CREATE TABLE edge (
    a TEXT NOT NULL,
    b TEXT NOT NULL,
    PRIMARY KEY (a, b)
);
