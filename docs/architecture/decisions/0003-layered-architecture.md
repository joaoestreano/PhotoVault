# ADR-0003: Arquitetura modular em camadas

- Status: Accepted
- Data: 2026-12-02

## Contexto

O projeto precisa separar interface, regras de negócio e detalhes de persistência/sistema operacional para facilitar testes e evolução.

## Decisão

Adotar separação em Presentation, Application, Domain e Infrastructure, com módulos por funcionalidade quando isso melhorar a coesão.

## Consequências

- Regras de domínio não devem depender de React, Tauri ou SQLite.
- A camada de aplicação coordena casos de uso.
- Infraestrutura implementa interfaces necessárias ao domínio/aplicação.
- Comandos Tauri atuam como adaptadores de entrada, não como local principal de regras de negócio.
