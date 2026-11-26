-- Q1: public interface/protocol/trait that a public symbol directly mentions.
SELECT DISTINCT i.id AS interface_symbol, m.from_id AS user_symbol
FROM mention m
JOIN symbol i ON i.id = m.to_id AND i.kind IN ('interface', 'protocol', 'trait')
JOIN public_sym ip ON ip.id = i.id
JOIN public_sym u ON u.id = m.from_id;
