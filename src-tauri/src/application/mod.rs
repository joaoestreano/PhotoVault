//! Camada de aplicação: casos de uso e coordenação de fluxos.
//!
//! Orquestra o domínio e as interfaces de infraestrutura para executar
//! operações completas (importar, buscar, organizar), validando regras
//! de aplicação.
//!
//! Limites de dependência: pode depender de `domain` e das interfaces
//! que ele define; não conhece Tauri, SQLite nem o sistema de arquivos.

pub mod catalog;
