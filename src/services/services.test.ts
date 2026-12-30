import { beforeEach, describe, expect, it, vi } from "vitest";

const { invoke, convertFileSrc, open, save } = vi.hoisted(() => ({
  invoke: vi.fn(),
  convertFileSrc: vi.fn((path: string) => `asset://${path}`),
  open: vi.fn(),
  save: vi.fn(),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke, convertFileSrc }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open, save }));

import {
  getMediaSrc,
  importFiles,
  pickFiles,
  searchMediaPage,
} from "./catalog";
import { errorMessage } from "./errors";

describe("serviços (PV-030)", () => {
  beforeEach(() => vi.clearAllMocks());

  it("importFiles chama o comando com os caminhos", async () => {
    invoke.mockResolvedValue({ imported: 2, skipped: 0, errors: [] });
    await expect(importFiles(["a.jpg", "b.mp4"])).resolves.toMatchObject({
      imported: 2,
    });
    expect(invoke).toHaveBeenCalledWith("import_files", {
      paths: ["a.jpg", "b.mp4"],
    });
  });

  it("searchMediaPage repassa filtro e paginação", async () => {
    invoke.mockResolvedValue({ items: [], total: 0 });
    const filter = {
      query: "praia",
      mediaType: null,
      dateFrom: null,
      dateTo: null,
      tag: null,
      camera: null,
      favoritesOnly: true,
      missingOnly: false,
    };
    await searchMediaPage(filter, 120, 240);
    expect(invoke).toHaveBeenCalledWith("search_media_page", {
      filter,
      limit: 120,
      offset: 240,
    });
  });

  it("pickFiles normaliza cancelamento e seleção única", async () => {
    open.mockResolvedValueOnce(null);
    await expect(pickFiles()).resolves.toBeNull();
    open.mockResolvedValueOnce("foto.jpg");
    await expect(pickFiles()).resolves.toEqual(["foto.jpg"]);
  });

  it("getMediaSrc autoriza no backend antes de converter", async () => {
    invoke.mockResolvedValue("C:/fotos/a.jpg");
    await expect(getMediaSrc(7)).resolves.toBe("asset://C:/fotos/a.jpg");
    expect(invoke).toHaveBeenCalledWith("authorize_media", { mediaId: 7 });
  });

  it("errorMessage extrai a mensagem do backend e usa fallback", () => {
    expect(errorMessage({ code: "x", message: "Sem acesso" }, "fb")).toBe(
      "Sem acesso",
    );
    expect(errorMessage(null, "fb")).toBe("fb");
    expect(errorMessage(new Error("boom"), "fb")).toBe("boom");
  });
});
