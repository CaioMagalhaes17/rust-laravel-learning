use crate::domain::enterprise::entities::{Passageiro, PassageiroId};

pub trait PassageiroRepository {
    fn buscar_por_id(&self, id: PassageiroId) -> Option<Passageiro>;
    fn salvar(&self, passageiro: Passageiro);
}
