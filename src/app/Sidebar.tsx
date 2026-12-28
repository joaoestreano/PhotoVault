import { SECTIONS, type SectionId } from "./sections";

interface SidebarProps {
  activeSection: SectionId;
  onNavigate: (section: SectionId) => void;
}

export default function Sidebar({ activeSection, onNavigate }: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="sidebar__brand">
        <span className="sidebar__logo" aria-hidden="true">
          ◉
        </span>
        <div>
          <strong>PhotoVault</strong>
          <span>Biblioteca local</span>
        </div>
      </div>

      <nav className="sidebar__nav" aria-label="Navegação principal">
        {SECTIONS.map((section) => (
          <button
            key={section.id}
            type="button"
            className={
              section.id === activeSection
                ? "sidebar__item sidebar__item--active"
                : "sidebar__item"
            }
            aria-current={section.id === activeSection ? "page" : undefined}
            onClick={() => onNavigate(section.id)}
          >
            <span className="sidebar__icon" aria-hidden="true">
              {section.icon}
            </span>
            <span>{section.label}</span>
          </button>
        ))}
      </nav>

      <p className="sidebar__footer">
        Seus arquivos permanecem no seu computador.
      </p>
    </aside>
  );
}
