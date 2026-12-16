use crate::domain::application::repositories::PassagemRepository;
use crate::domain::enterprise::entities::{Passagem, PassagemId};

pub fn buscar(repositorio: &impl PassagemRepository, id: PassagemId) -> Result<Passagem, Erro> {
    repositorio.buscar_por_id(id).ok_or(Erro::NaoEncontrado(id))
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    #[error("passagem {0:?} não encontrada")]
    NaoEncontrado(PassagemId),
}
