mod cidade;
mod itinerario;
mod onibus;
mod passageiro;
mod passagem;
mod viagem;

pub use cidade::{Cidade, CidadeId, ErroCidade};
pub use itinerario::{ErroItinerario, Itinerario, ItinerarioId};
pub use onibus::{ErroOnibus, Onibus, OnibusId};
pub use passageiro::{ErroPassageiro, Passageiro, PassageiroId};
pub use passagem::{ErroPassagem, Passagem, PassagemId};
pub use viagem::{Viagem, ViagemId};

#[cfg(test)]
#[path = "__tests__/tests.rs"]
mod tests;
