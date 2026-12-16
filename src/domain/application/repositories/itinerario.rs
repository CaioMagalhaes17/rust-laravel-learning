use crate::domain::enterprise::entities::{Itinerario, ItinerarioId};

pub trait ItinerarioRepository {
    fn buscar_por_id(&self, id: ItinerarioId) -> Option<Itinerario>;
    fn salvar(&self, itinerario: Itinerario);
}
