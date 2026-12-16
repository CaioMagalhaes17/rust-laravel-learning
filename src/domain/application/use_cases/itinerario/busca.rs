use crate::domain::application::repositories::ItinerarioRepository;
use crate::domain::enterprise::entities::{Itinerario, ItinerarioId};

pub fn buscar(repositorio: &impl ItinerarioRepository, id: ItinerarioId) -> Result<Itinerario, Erro> {
    repositorio.buscar_por_id(id).ok_or(Erro::NaoEncontrado(id))
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    #[error("itinerário {0:?} não encontrado")]
    NaoEncontrado(ItinerarioId),
}
