import { useState } from "react";
import Sidebar from "./Sidebar";
import { SECTIONS, type SectionId } from "./sections";
import "../styles/app.css";

export default function App() {
  const [activeSection, setActiveSection] = useState<SectionId>("biblioteca");
  const section =
    SECTIONS.find((item) => item.id === activeSection) ?? SECTIONS[0];

  return (
    <div className="app-shell">
      <Sidebar activeSection={activeSection} onNavigate={setActiveSection} />

      <main className="content">
        <header className="content__header">
          <h1>{section.title}</h1>
          <p>{section.description}</p>
        </header>

        <section className="content__body" aria-label={section.title}>
          <div className="empty-state">
            <span className="empty-state__icon" aria-hidden="true">
              {section.icon}
            </span>
            <h2>{section.emptyTitle}</h2>
            <p>{section.emptyDescription}</p>
          </div>
        </section>
      </main>
    </div>
  );
}
