# Site de l'ESR (INSA Toulouse)

## Démarrer
    cp .env.example .env      # puis choisir un mot de passe (lettres et chiffres)
    docker compose up --build

Site : http://localhost:8080/boutique

Développement du frontend (Node.js requis) : `cd frontend && npm install && npm run dev`.

## Organisation
- `commun/` : code partagé (logs, base de données, serveur)
- `services/gateway` : point d'entrée public (port 3000 en local)
- `frontend` : interface React, servie par nginx (port 8080)
- `services/auth` : authentification (à écrire)
- `services/catalogue` : produits
- `services/commandes` : commandes et export Excel (à écrire)

## Ajouter un produit de test
    docker compose exec postgres psql -U esr -c \
      "INSERT INTO catalogue.produits (nom, prix_centimes) VALUES ('Pommes', 150);"
