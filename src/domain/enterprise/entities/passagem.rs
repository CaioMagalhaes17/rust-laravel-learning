use super::{PassageiroId, Viagem, ViagemId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PassagemId(pub u64);

#[derive(Debug, Clone)]
pub struct Passagem {
    id: PassagemId,
    passageiro_id: PassageiroId,
    viagem_id: ViagemId,
    assento: u16,
}

impl Passagem {
    pub fn new(
        id: PassagemId,
        passageiro_id: PassageiroId,
        viagem: &Viagem,
        assento: u16,
    ) -> Result<Self, ErroPassagem> {
        let capacidade = viagem.capacidade();
        if !(1..=capacidade).contains(&assento) {
            return Err(ErroPassagem { assento, capacidade });
        }

        Ok(Self {
            id,
            passageiro_id,
            viagem_id: viagem.id(),
            assento,
        })
    }

    pub fn id(&self) -> PassagemId {
        self.id
    }

    pub fn passageiro_id(&self) -> PassageiroId {
        self.passageiro_id
    }

    pub fn viagem_id(&self) -> ViagemId {
        self.viagem_id
    }

    pub fn assento(&self) -> u16 {
        self.assento
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("o assento {assento} está fora do intervalo de 1 a {capacidade}")]
pub struct ErroPassagem {
    pub assento: u16,
    pub capacidade: u16,
}
