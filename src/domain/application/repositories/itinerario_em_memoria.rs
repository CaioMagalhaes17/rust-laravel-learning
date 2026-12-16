use std::collections::HashMap;
use std::sync::Mutex;

use super::ItinerarioRepository;
use crate::domain::enterprise::entities::{Itinerario, ItinerarioId};

#[derive(Default)]
pub struct ItinerarioEmMemoria {
    itinerarios: Mutex<HashMap<ItinerarioId, Itinerario>>,
}

impl ItinerarioEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ItinerarioRepository for ItinerarioEmMemoria {
    fn buscar_por_id(&self, id: ItinerarioId) -> Option<Itinerario> {
        self.itinerarios.lock().unwrap().get(&id).cloned()
    }

    fn salvar(&self, itinerario: Itinerario) {
        self.itinerarios.lock().unwrap().insert(itinerario.id(), itinerario);
    }
}
