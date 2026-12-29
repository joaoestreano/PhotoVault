export type SectionId =
  | "biblioteca"
  | "albuns"
  | "favoritos"
  | "tags"
  | "duplicados"
  | "configuracoes";

export interface Section {
  id: SectionId;
  label: string;
  icon: string;
  title: string;
  description: string;
  emptyTitle: string;
  emptyDescription: string;
}

export const SECTIONS: Section[] = [
  {
    id: "biblioteca",
    label: "Biblioteca",
    icon: "▦",
    title: "Biblioteca",
    description: "Todas as fotos e vídeos catalogados localmente.",
    emptyTitle: "Nenhuma mídia catalogada ainda",
    emptyDescription:
      "Importe arquivos ou indexe uma pasta para começar a montar sua biblioteca.",
  },
  {
    id: "albuns",
    label: "Álbuns",
    icon: "▤",
    title: "Álbuns",
    description: "Agrupamentos manuais montados por você.",
    emptyTitle: "Nenhum álbum criado",
    emptyDescription:
      "Álbuns organizam suas mídias sem mover os arquivos originais.",
  },
  {
    id: "favoritos",
    label: "Favoritos",
    icon: "★",
    title: "Favoritos",
    description: "As mídias que você marcou como favoritas.",
    emptyTitle: "Nenhum favorito ainda",
    emptyDescription:
      "Marque mídias como favoritas para encontrá-las rápido aqui.",
  },
  {
    id: "tags",
    label: "Tags",
    icon: "#",
    title: "Tags",
    description: "Rótulos livres para organizar e filtrar suas mídias.",
    emptyTitle: "Nenhuma tag criada",
    emptyDescription: "Crie tags para encontrar mídias pelo tema.",
  },
  {
    id: "duplicados",
    label: "Duplicados",
    icon: "⧉",
    title: "Duplicados",
    description: "Arquivos com o mesmo conteúdo, identificados por hash.",
    emptyTitle: "Nenhum duplicado identificado",
    emptyDescription:
      "Quando houver arquivos com conteúdo idêntico, eles aparecem agrupados aqui.",
  },
  {
    id: "configuracoes",
    label: "Configurações",
    icon: "⚙",
    title: "Configurações",
    description: "Pastas monitoradas e preferências do PhotoVault.",
    emptyTitle: "Nada configurado ainda",
    emptyDescription: "As opções do aplicativo aparecem nesta seção.",
  },
];
