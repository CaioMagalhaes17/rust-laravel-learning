#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PassageiroId(pub u64);

#[derive(Debug, Clone)]
pub struct Passageiro {
    id: PassageiroId,
    nome: String,
}

impl Passageiro {
    pub fn new(id: PassageiroId, nome: &str) -> Result<Self, ErroPassageiro> {
        let nome = nome.trim();
        if nome.is_empty() {
            return Err(ErroPassageiro);
        }

        Ok(Self {
            id,
            nome: nome.to_owned(),
        })
    }

    pub fn id(&self) -> PassageiroId {
        self.id
    }

    pub fn nome(&self) -> &str {
        &self.nome
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("o nome do passageiro não pode ficar vazio")]
pub struct ErroPassageiro;
