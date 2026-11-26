-- Q3: public symbol whose reach closure contains a type node with origin external.
SELECT DISTINCT r.seed AS public_symbol, n.text AS external_type_text
FROM v_reach r
JOIN node n ON n.id = r.node
WHERE n.origin = 'external';
