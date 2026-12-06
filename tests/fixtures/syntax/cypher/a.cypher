// zork line comment
/* zork block comment */
MATCH (zork:Zork {name: "zork text"})-[:OWNS]->(item:Item)
WHERE zork.count > $limit
RETURN zork.name AS label, count(item) AS total
ORDER BY total DESC
LIMIT 10;
