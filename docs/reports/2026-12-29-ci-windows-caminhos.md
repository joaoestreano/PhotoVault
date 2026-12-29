# Correção de CI — caminhos canonicalizados no Windows

Data: 2026-12-29

## O que foi feito

- A varredura de diretório (PV-026) canonicalizava a raiz e devolvia
  caminhos canonicalizados. No Windows isso adiciona o prefixo `\\?\`,
  quebrando a comparação com os caminhos do catálogo na sincronização
  de pastas monitoradas (arquivo removido não era marcado ausente) e
  poluindo a interface.
- Agora a canonicalização continua validando o escopo, mas os arquivos
  encontrados são devolvidos sob a raiz como o usuário a escolheu.
- O registro de pasta monitorada também guarda o caminho escolhido,
  sem o prefixo; a validação de escopo canonicaliza a cada uso.

## Validação

Suíte isolada verde (31 testes) com Clippy limpo. A confirmação no
Windows é o CI deste commit.

## Segunda causa encontrada

O teste de travessia de caminho usava `/dados/fotos` como raiz
absoluta, o que só é absoluto no Unix; no Windows falta a unidade e o
teste falhava. O teste agora monta a raiz a partir do diretório
temporário do sistema.
