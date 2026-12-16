use crate::domain::enterprise::entities::{Cidade, CidadeId};

pub trait CidadeRepository {
    fn buscar_por_id(&self, id: CidadeId) -> Option<Cidade>;
    fn salvar(&self, cidade: Cidade);
}
