use crate::domain::application::repositories::ViagemRepository;
use crate::domain::enterprise::entities::{Viagem, ViagemId};

pub fn buscar(repositorio: &impl ViagemRepository, id: ViagemId) -> Result<Viagem, Erro> {
    repositorio.buscar_por_id(id).ok_or(Erro::NaoEncontrado(id))
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    #[error("viagem {0:?} não encontrada")]
    NaoEncontrado(ViagemId),
}
