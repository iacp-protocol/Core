# OP-P2-PROFILE-JSON-0001-AMBIG-0001

## Objet
Constat d’une ambiguïté interprétative entre PROFILE-JSON-0001 §2.2 et §4.2 concernant le test de type sur la valeur JSON associée à `structure_version`.

## Références textuelles (citations)
PROFILE-JSON-0001 §2.2 :
"In this encoding, the Core field structure_version is mapped to a JSON object member named 'structure_version'. The value associated with this member is a JSON string."

PROFILE-JSON-0001 §4.2 :
"No semantic meaning, classification, comparison, correlation, transformation, prioritization, or inference is performed on any JSON member name or value."

## Constat mécanique
Deux comportements d’implémentation distincts apparaissent plausibles au regard des textes gelés :

- Option A : mapping effectué uniquement lorsque la valeur JSON est une chaîne.
- Option B : mapping effectué sans condition de type sur la valeur JSON.

Le texte du Profile ne précise pas lequel doit être adopté.

## Effet
Une divergence de verdict Red Team a été observée sur une implémentation P2 associée.

## Statut
Ambiguïté consignée. Aucune résolution apportée.
