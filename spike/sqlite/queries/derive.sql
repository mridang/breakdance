-- public(id): visibility public/protected, not internal, and every ancestor public/protected.
WITH RECURSIVE p(id) AS (
    SELECT id FROM symbol
     WHERE visibility IN ('public', 'protected') AND internal = 0 AND parent_id IS NULL
    UNION
    SELECT s.id FROM symbol s JOIN p ON s.parent_id = p.id
     WHERE s.visibility IN ('public', 'protected') AND s.internal = 0
)
INSERT INTO public_sym (id) SELECT id FROM p;

-- reach(a, b) edges: mentions, supertype, type args, and a symbol to each of its public members.
INSERT INTO edge (a, b)
SELECT from_id, to_id FROM mention
UNION
SELECT from_id, to_id FROM supertype
UNION
SELECT outer_id, arg_id FROM typearg
UNION
SELECT s.parent_id, s.id FROM symbol s JOIN public_sym p ON p.id = s.id
 WHERE s.parent_id IS NOT NULL;
