CREATE TABLE commandes (
    id        INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    nom       TEXT NOT NULL,
    prenom    TEXT NOT NULL,
    email     TEXT NOT NULL,
    telephone TEXT NOT NULL,
    creee_le  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Le nom et le prix sont recopiés : une commande reste lisible
-- même si le produit est ensuite retiré du catalogue.
CREATE TABLE lignes_commande (
    commande_id   INTEGER NOT NULL REFERENCES commandes(id) ON DELETE CASCADE,
    produit_nom   TEXT    NOT NULL,
    prix_centimes INTEGER NOT NULL,
    quantite      INTEGER NOT NULL CHECK (quantite > 0)
);
