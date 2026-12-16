use std::collections::HashMap;
use std::sync::Mutex;

use super::ViagemRepository;
use crate::domain::enterprise::entities::{Viagem, ViagemId};

#[derive(Default)]
pub struct ViagemEmMemoria {
    viagens: Mutex<HashMap<ViagemId, Viagem>>,
}

impl ViagemEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ViagemRepository for ViagemEmMemoria {
    fn buscar_por_id(&self, id: ViagemId) -> Option<Viagem> {
        self.viagens.lock().unwrap().get(&id).cloned()
    }

    fn salvar(&self, viagem: Viagem) {
        self.viagens.lock().unwrap().insert(viagem.id(), viagem);
    }
}
