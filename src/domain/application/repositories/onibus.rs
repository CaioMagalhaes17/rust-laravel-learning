use crate::domain::enterprise::entities::{Onibus, OnibusId};

pub trait OnibusRepository {
    fn buscar_por_id(&self, id: OnibusId) -> Option<Onibus>;
    fn salvar(&self, onibus: Onibus);
}
