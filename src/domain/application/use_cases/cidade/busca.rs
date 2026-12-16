use crate::domain::application::repositories::CidadeRepository;
use crate::domain::enterprise::entities::{Cidade, CidadeId};

pub fn buscar(repositorio: &impl CidadeRepository, id: CidadeId) -> Result<Cidade, Erro> {
    repositorio.buscar_por_id(id).ok_or(Erro::NaoEncontrado(id))
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    #[error("cidade {0:?} não encontrada")]
    NaoEncontrado(CidadeId),
}
