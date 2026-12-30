import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import Sidebar from "./Sidebar";
import { formatFileSize } from "../features/gallery/format";

describe("fluxos principais (PV-030)", () => {
  it("navegação lateral troca de seção", async () => {
    const onNavigate = vi.fn();
    render(<Sidebar activeSection="biblioteca" onNavigate={onNavigate} />);
    await userEvent.click(screen.getByRole("button", { name: /álbuns/i }));
    expect(onNavigate).toHaveBeenCalledWith("albuns");
    expect(screen.getByRole("button", { name: /biblioteca/i })).toHaveAttribute(
      "aria-current",
      "page",
    );
  });

  it("formata tamanhos de arquivo para a galeria", () => {
    expect(formatFileSize(512)).toBe("512 B");
    expect(formatFileSize(2048)).toBe("2,0 KB");
    expect(formatFileSize(5 * 1024 * 1024)).toBe("5,0 MB");
  });
});
