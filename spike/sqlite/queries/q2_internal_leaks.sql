-- Q2: public symbol whose reach closure contains a symbol that is not public.
SELECT DISTINCT r.seed AS public_symbol, s.id AS hidden_symbol
FROM v_reach r
JOIN symbol s ON s.id = r.node
WHERE NOT EXISTS (SELECT 1 FROM public_sym p WHERE p.id = s.id);
