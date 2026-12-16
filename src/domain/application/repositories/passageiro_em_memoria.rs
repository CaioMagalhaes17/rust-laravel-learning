use std::collections::HashMap;
use std::sync::Mutex;

use super::PassageiroRepository;
use crate::domain::enterprise::entities::{Passageiro, PassageiroId};

#[derive(Default)]
pub struct PassageiroEmMemoria {
    passageiros: Mutex<HashMap<PassageiroId, Passageiro>>,
}

impl PassageiroEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PassageiroRepository for PassageiroEmMemoria {
    fn buscar_por_id(&self, id: PassageiroId) -> Option<Passageiro> {
        self.passageiros.lock().unwrap().get(&id).cloned()
    }

    fn salvar(&self, passageiro: Passageiro) {
        self.passageiros.lock().unwrap().insert(passageiro.id(), passageiro);
    }
}
