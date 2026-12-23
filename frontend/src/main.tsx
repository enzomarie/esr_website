import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { BrowserRouter, Link, Route, Routes } from "react-router";
import Boutique from "./pages/Boutique";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <BrowserRouter>
      <nav>
        <Link to="/">Accueil</Link> | <Link to="/boutique">Boutique</Link>
      </nav>
      <Routes>
        <Route path="/" element={<h1>Épicerie Solidaire et Responsable</h1>} />
        <Route path="/boutique" element={<Boutique />} />
      </Routes>
    </BrowserRouter>
  </StrictMode>,
);
