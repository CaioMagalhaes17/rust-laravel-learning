use std::collections::HashMap;
use std::sync::Mutex;

use super::CidadeRepository;
use crate::domain::enterprise::entities::{Cidade, CidadeId};

#[derive(Default)]
pub struct CidadeEmMemoria {
    cidades: Mutex<HashMap<CidadeId, Cidade>>,
}

impl CidadeEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl CidadeRepository for CidadeEmMemoria {
    fn buscar_por_id(&self, id: CidadeId) -> Option<Cidade> {
        self.cidades.lock().unwrap().get(&id).cloned()
    }

    fn salvar(&self, cidade: Cidade) {
        self.cidades.lock().unwrap().insert(cidade.id(), cidade);
    }
}
