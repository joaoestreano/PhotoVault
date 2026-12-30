import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import Button from "./Button";
import { Alert, EmptyState } from "./Feedback";
import TextField from "./TextField";

describe("componentes (PV-030)", () => {
  it("Button dispara onClick e respeita loading", async () => {
    const onClick = vi.fn();
    const { rerender } = render(<Button onClick={onClick}>Salvar</Button>);
    await userEvent.click(screen.getByRole("button", { name: /salvar/i }));
    expect(onClick).toHaveBeenCalledTimes(1);
    rerender(
      <Button loading onClick={onClick}>
        Salvando
      </Button>,
    );
    expect(screen.getByRole("button", { name: /salvando/i })).toBeDisabled();
  });

  it("EmptyState e Alert exibem título, descrição e papel acessível", () => {
    render(
      <>
        <EmptyState icon="▦" title="Nada aqui" description="Importe algo." />
        <Alert kind="error">Falhou</Alert>
      </>,
    );
    expect(screen.getByRole("heading", { name: "Nada aqui" })).toBeVisible();
    expect(screen.getByText("Importe algo.")).toBeVisible();
    expect(screen.getByRole("alert")).toHaveTextContent("Falhou");
  });

  it("TextField associa label e propaga digitação", async () => {
    const onChange = vi.fn();
    render(<TextField label="Nome" value="" onChange={onChange} />);
    await userEvent.type(screen.getByLabelText("Nome"), "a");
    expect(onChange).toHaveBeenCalled();
  });
});
