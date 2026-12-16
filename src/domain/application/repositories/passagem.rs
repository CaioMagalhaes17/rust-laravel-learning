use crate::domain::enterprise::entities::{Passagem, PassagemId};

pub trait PassagemRepository {
    fn buscar_por_id(&self, id: PassagemId) -> Option<Passagem>;
    fn salvar(&self, passagem: Passagem);
}
