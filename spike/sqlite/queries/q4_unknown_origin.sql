-- Q4: public symbol whose reach closure contains a type node with origin unknown.
SELECT DISTINCT r.seed AS public_symbol, n.text AS type_text
FROM v_reach r
JOIN node n ON n.id = r.node
WHERE n.origin = 'unknown';
