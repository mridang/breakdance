-- Transitive closure of reach, seeded from every public symbol (recursive CTE over edge).
CREATE VIEW v_reach AS
WITH RECURSIVE r(seed, node) AS (
    SELECT p.id, e.b FROM public_sym p JOIN edge e ON e.a = p.id
    UNION
    SELECT r.seed, e.b FROM r JOIN edge e ON e.a = r.node
)
SELECT seed, node FROM r;
