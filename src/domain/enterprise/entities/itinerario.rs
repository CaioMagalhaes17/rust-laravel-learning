use super::CidadeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItinerarioId(pub u64);

#[derive(Debug, Clone)]
pub struct Itinerario {
    id: ItinerarioId,
    cidades: Vec<CidadeId>,
}

impl Itinerario {
    pub fn new(id: ItinerarioId, cidades: Vec<CidadeId>) -> Result<Self, ErroItinerario> {
        if cidades.len() < 2 {
            return Err(ErroItinerario::CidadesInsuficientes);
        }
        if cidades.windows(2).any(|par| par[0] == par[1]) {
            return Err(ErroItinerario::CidadeConsecutivaRepetida);
        }

        Ok(Self { id, cidades })
    }

    pub fn id(&self) -> ItinerarioId {
        self.id
    }

    pub fn cidades(&self) -> &[CidadeId] {
        &self.cidades
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ErroItinerario {
    #[error("o itinerário deve passar por pelo menos duas cidades")]
    CidadesInsuficientes,
    #[error("o itinerário não pode repetir a mesma cidade em paradas consecutivas")]
    CidadeConsecutivaRepetida,
}
