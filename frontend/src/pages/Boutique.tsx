import { useEffect, useState } from "react";

type Produit = { id: number; nom: string; prix_centimes: number };

export default function Boutique() {
  const [produits, setProduits] = useState<Produit[]>([]);
  const [erreur, setErreur] = useState(false);

  // Charge les produits une fois, à l'affichage de la page.
  useEffect(() => {
    fetch("/api/produits")
      .then((reponse) => {
        if (!reponse.ok) throw new Error();
        return reponse.json();
      })
      .then(setProduits)
      .catch(() => setErreur(true));
  }, []);

  if (erreur) return <p>Impossible de charger les produits.</p>;

  return (
    <>
      <h1>Boutique</h1>
      <ul>
        {produits.map((p) => (
          <li key={p.id}>
            {p.nom} : {(p.prix_centimes / 100).toFixed(2)} €
          </li>
        ))}
      </ul>
    </>
  );
}
