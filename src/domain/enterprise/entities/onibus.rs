#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OnibusId(pub u64);

#[derive(Debug, Clone)]
pub struct Onibus {
    id: OnibusId,
    placa: String,
    capacidade: u16,
}

impl Onibus {
    pub fn new(id: OnibusId, placa: &str, capacidade: u16) -> Result<Self, ErroOnibus> {
        let placa = placa.trim();
        if placa.is_empty() {
            return Err(ErroOnibus::PlacaVazia);
        }
        if capacidade == 0 {
            return Err(ErroOnibus::CapacidadeZero);
        }

        Ok(Self {
            id,
            placa: placa.to_owned(),
            capacidade,
        })
    }

    pub fn id(&self) -> OnibusId {
        self.id
    }

    pub fn placa(&self) -> &str {
        &self.placa
    }

    pub fn capacidade(&self) -> u16 {
        self.capacidade
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ErroOnibus {
    #[error("a placa do ônibus não pode ficar vazia")]
    PlacaVazia,
    #[error("o ônibus deve ter pelo menos um assento")]
    CapacidadeZero,
}
