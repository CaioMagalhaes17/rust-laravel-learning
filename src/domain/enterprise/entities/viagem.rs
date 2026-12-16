use std::time::SystemTime;

use super::{ItinerarioId, Onibus, OnibusId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ViagemId(pub u64);

#[derive(Debug, Clone)]
pub struct Viagem {
    id: ViagemId,
    itinerario_id: ItinerarioId,
    onibus_id: OnibusId,
    partida: SystemTime,
    capacidade: u16,
}

impl Viagem {
    pub fn new(id: ViagemId, itinerario_id: ItinerarioId, onibus: &Onibus, partida: SystemTime) -> Self {
        Self {
            id,
            itinerario_id,
            onibus_id: onibus.id(),
            partida,
            capacidade: onibus.capacidade(),
        }
    }

    pub fn id(&self) -> ViagemId {
        self.id
    }

    pub fn itinerario_id(&self) -> ItinerarioId {
        self.itinerario_id
    }

    pub fn onibus_id(&self) -> OnibusId {
        self.onibus_id
    }

    pub fn partida(&self) -> SystemTime {
        self.partida
    }

    pub fn capacidade(&self) -> u16 {
        self.capacidade
    }
}
