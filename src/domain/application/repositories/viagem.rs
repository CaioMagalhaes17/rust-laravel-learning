use crate::domain::enterprise::entities::{Viagem, ViagemId};

pub trait ViagemRepository {
    fn buscar_por_id(&self, id: ViagemId) -> Option<Viagem>;
    fn salvar(&self, viagem: Viagem);
}
