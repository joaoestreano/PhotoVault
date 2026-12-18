//! Camada de apresentação do backend: comandos Tauri registrados.
//!
//! Cada comando valida seus argumentos e delega a lógica a um caso de uso
//! da camada de aplicação. Nenhuma regra de negócio vive aqui.
//!
//! Limites de dependência: pode depender de `application` e `domain`;
//! nunca acessa `infrastructure` diretamente nem expõe tipos internos
//! ao frontend sem um contrato explícito.
