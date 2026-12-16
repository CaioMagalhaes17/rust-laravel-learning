use std::collections::HashMap;
use std::sync::Mutex;

use super::OnibusRepository;
use crate::domain::enterprise::entities::{Onibus, OnibusId};

#[derive(Default)]
pub struct OnibusEmMemoria {
    onibus: Mutex<HashMap<OnibusId, Onibus>>,
}

impl OnibusEmMemoria {
    pub fn new() -> Self {
        Self::default()
    }
}

impl OnibusRepository for OnibusEmMemoria {
    fn buscar_por_id(&self, id: OnibusId) -> Option<Onibus> {
        self.onibus.lock().unwrap().get(&id).cloned()
    }

    fn salvar(&self, onibus: Onibus) {
        self.onibus.lock().unwrap().insert(onibus.id(), onibus);
    }
}
