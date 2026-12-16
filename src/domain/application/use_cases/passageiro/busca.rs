use crate::domain::application::repositories::PassageiroRepository;
use crate::domain::enterprise::entities::{Passageiro, PassageiroId};

pub fn buscar(repositorio: &impl PassageiroRepository, id: PassageiroId) -> Result<Passageiro, Erro> {
    repositorio.buscar_por_id(id).ok_or(Erro::NaoEncontrado(id))
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    #[error("passageiro {0:?} não encontrado")]
    NaoEncontrado(PassageiroId),
}
