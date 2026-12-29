import { useState } from "react";
import Sidebar from "./Sidebar";
import { SECTIONS, type SectionId } from "./sections";
import { Button, EmptyState, Modal } from "../components";
import Gallery from "../features/gallery/Gallery";
import WatchedFolders from "../features/settings/WatchedFolders";
import BackupPanel from "../features/settings/BackupPanel";
import Duplicates from "../features/duplicates/Duplicates";
import Albums from "../features/albums/Albums";
import Tags from "../features/tags/Tags";
import Favorites from "../features/favorites/Favorites";
import "../styles/app.css";
import "../styles/components.css";

export default function App() {
  const [activeSection, setActiveSection] = useState<SectionId>("biblioteca");
  const [aboutOpen, setAboutOpen] = useState(false);
  const section =
    SECTIONS.find((item) => item.id === activeSection) ?? SECTIONS[0];

  return (
    <div className="app-shell">
      <Sidebar activeSection={activeSection} onNavigate={setActiveSection} />

      <main className="content">
        <header className="content__header content__header--row">
          <div>
            <h1>{section.title}</h1>
            <p>{section.description}</p>
          </div>
          <Button variant="ghost" onClick={() => setAboutOpen(true)}>
            Sobre
          </Button>
        </header>

        <section className="content__body" aria-label={section.title}>
          {section.id === "biblioteca" ? (
            <Gallery />
          ) : section.id === "favoritos" ? (
            <Favorites />
          ) : section.id === "albuns" ? (
            <Albums />
          ) : section.id === "tags" ? (
            <Tags />
          ) : section.id === "duplicados" ? (
            <Duplicates />
          ) : section.id === "configuracoes" ? (
            <>
              <WatchedFolders />
              <BackupPanel />
            </>
          ) : (
            <EmptyState
              icon={section.icon}
              title={section.emptyTitle}
              description={section.emptyDescription}
            />
          )}
        </section>
      </main>

      {aboutOpen ? (
        <Modal title="Sobre o PhotoVault" onClose={() => setAboutOpen(false)}>
          <p>
            O PhotoVault cataloga suas fotos e vídeos localmente, sem mover nem
            alterar os arquivos originais. O catálogo fica em um banco SQLite no
            seu computador.
          </p>
        </Modal>
      ) : null}
    </div>
  );
}
