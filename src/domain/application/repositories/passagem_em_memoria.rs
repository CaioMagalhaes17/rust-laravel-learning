use std::collections::HashMap;
use std::sync::Mutex;

use super::PassagemRepository;
use crate::domain::enterprise::entities::{Passagem, PassagemId};

#[derive(Default)]
pub struct PassagemEmMemoria {
    passagens: Mutex<HashMap<PassagemId, Passagem>>,
}

impl PassagemEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PassagemRepository for PassagemEmMemoria {
    fn buscar_por_id(&self, id: PassagemId) -> Option<Passagem> {
        self.passagens.lock().unwrap().get(&id).cloned()
    }

    fn salvar(&self, passagem: Passagem) {
        self.passagens.lock().unwrap().insert(passagem.id(), passagem);
    }
}
