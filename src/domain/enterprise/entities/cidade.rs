#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CidadeId(pub u64);

#[derive(Debug, Clone)]
pub struct Cidade {
    id: CidadeId,
    nome: String,
}

impl Cidade {
    pub fn new(id: CidadeId, nome: &str) -> Result<Self, ErroCidade> {
        let nome = nome.trim();
        if nome.is_empty() {
            return Err(ErroCidade);
        }

        Ok(Self {
            id,
            nome: nome.to_owned(),
        })
    }

    pub fn id(&self) -> CidadeId {
        self.id
    }

    pub fn nome(&self) -> &str {
        &self.nome
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("o nome da cidade não pode ficar vazio")]
pub struct ErroCidade;
