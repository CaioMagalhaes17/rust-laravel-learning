mod memory;

pub use memory::{
    CidadeEmMemoria, ItinerarioEmMemoria, OnibusEmMemoria, PassageiroEmMemoria, PassagemEmMemoria, ViagemEmMemoria,
};

use crate::domain::enterprise::entities::{
    Cidade, CidadeId, Itinerario, ItinerarioId, Onibus, OnibusId, Passageiro, PassageiroId, Passagem, PassagemId,
    Viagem, ViagemId,
};

pub trait OnibusRepository {
    fn buscar_por_id(&self, id: OnibusId) -> Option<Onibus>;
    fn salvar(&mut self, onibus: Onibus);
}

pub trait CidadeRepository {
    fn buscar_por_id(&self, id: CidadeId) -> Option<Cidade>;
    fn salvar(&mut self, cidade: Cidade);
}

pub trait PassageiroRepository {
    fn buscar_por_id(&self, id: PassageiroId) -> Option<Passageiro>;
    fn salvar(&mut self, passageiro: Passageiro);
}

pub trait ItinerarioRepository {
    fn buscar_por_id(&self, id: ItinerarioId) -> Option<Itinerario>;
    fn salvar(&mut self, itinerario: Itinerario);
}

pub trait ViagemRepository {
    fn buscar_por_id(&self, id: ViagemId) -> Option<Viagem>;
    fn salvar(&mut self, viagem: Viagem);
}

pub trait PassagemRepository {
    fn buscar_por_id(&self, id: PassagemId) -> Option<Passagem>;
    fn salvar(&mut self, passagem: Passagem);
}
