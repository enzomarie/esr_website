CREATE TABLE produits (
    id            INTEGER GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    nom           TEXT    NOT NULL,
    prix_centimes INTEGER NOT NULL CHECK (prix_centimes >= 0),
    disponible    BOOLEAN NOT NULL DEFAULT TRUE
);
