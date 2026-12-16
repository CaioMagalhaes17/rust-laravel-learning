use std::collections::HashMap;

use super::{
    CidadeRepository, ItinerarioRepository, OnibusRepository, PassageiroRepository, PassagemRepository,
    ViagemRepository,
};
use crate::domain::enterprise::entities::{
    Cidade, CidadeId, Itinerario, ItinerarioId, Onibus, OnibusId, Passageiro, PassageiroId, Passagem, PassagemId,
    Viagem, ViagemId,
};

#[derive(Default)]
pub struct OnibusEmMemoria {
    onibus: HashMap<OnibusId, Onibus>,
}

impl OnibusEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl OnibusRepository for OnibusEmMemoria {
    fn buscar_por_id(&self, id: OnibusId) -> Option<Onibus> {
        self.onibus.get(&id).cloned()
    }

    fn salvar(&mut self, onibus: Onibus) {
        self.onibus.insert(onibus.id(), onibus);
    }
}

#[derive(Default)]
pub struct CidadeEmMemoria {
    cidades: HashMap<CidadeId, Cidade>,
}

impl CidadeEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl CidadeRepository for CidadeEmMemoria {
    fn buscar_por_id(&self, id: CidadeId) -> Option<Cidade> {
        self.cidades.get(&id).cloned()
    }

    fn salvar(&mut self, cidade: Cidade) {
        self.cidades.insert(cidade.id(), cidade);
    }
}

#[derive(Default)]
pub struct PassageiroEmMemoria {
    passageiros: HashMap<PassageiroId, Passageiro>,
}

impl PassageiroEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PassageiroRepository for PassageiroEmMemoria {
    fn buscar_por_id(&self, id: PassageiroId) -> Option<Passageiro> {
        self.passageiros.get(&id).cloned()
    }

    fn salvar(&mut self, passageiro: Passageiro) {
        self.passageiros.insert(passageiro.id(), passageiro);
    }
}

#[derive(Default)]
pub struct ItinerarioEmMemoria {
    itinerarios: HashMap<ItinerarioId, Itinerario>,
}

impl ItinerarioEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ItinerarioRepository for ItinerarioEmMemoria {
    fn buscar_por_id(&self, id: ItinerarioId) -> Option<Itinerario> {
        self.itinerarios.get(&id).cloned()
    }

    fn salvar(&mut self, itinerario: Itinerario) {
        self.itinerarios.insert(itinerario.id(), itinerario);
    }
}

#[derive(Default)]
pub struct ViagemEmMemoria {
    viagens: HashMap<ViagemId, Viagem>,
}

impl ViagemEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ViagemRepository for ViagemEmMemoria {
    fn buscar_por_id(&self, id: ViagemId) -> Option<Viagem> {
        self.viagens.get(&id).cloned()
    }

    fn salvar(&mut self, viagem: Viagem) {
        self.viagens.insert(viagem.id(), viagem);
    }
}

#[derive(Default)]
pub struct PassagemEmMemoria {
    passagens: HashMap<PassagemId, Passagem>,
}

impl PassagemEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PassagemRepository for PassagemEmMemoria {
    fn buscar_por_id(&self, id: PassagemId) -> Option<Passagem> {
        self.passagens.get(&id).cloned()
    }

    fn salvar(&mut self, passagem: Passagem) {
        self.passagens.insert(passagem.id(), passagem);
    }
}
