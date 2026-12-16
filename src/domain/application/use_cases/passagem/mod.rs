mod busca;

pub use busca::{Erro, buscar};

#[cfg(test)]
#[path = "__tests__/busca.rs"]
mod tests;
