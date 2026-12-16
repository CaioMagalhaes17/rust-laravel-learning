use crate::domain::application::repositories::OnibusRepository;
use crate::domain::enterprise::entities::{Onibus, OnibusId};

pub fn buscar(repositorio: &impl OnibusRepository, id: OnibusId) -> Result<Onibus, Erro> {
    repositorio.buscar_por_id(id).ok_or(Erro::NaoEncontrado(id))
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    #[error("ônibus {0:?} não encontrado")]
    NaoEncontrado(OnibusId),
}
