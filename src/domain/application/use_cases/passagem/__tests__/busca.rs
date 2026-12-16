use std::time::{Duration, UNIX_EPOCH};

use super::{Erro, buscar};
use crate::domain::application::repositories::{PassagemEmMemoria, PassagemRepository};
use crate::domain::enterprise::entities::{
    ItinerarioId, Onibus, OnibusId, Passageiro, PassageiroId, Passagem, PassagemId, Viagem, ViagemId,
};

#[test]
fn busca_passagem_salva_e_rejeita_id_inexistente() {
    let mut repositorio = PassagemEmMemoria::new();
    let passageiro = Passageiro::new(PassageiroId(1), "Ana").unwrap();
    let onibus = Onibus::new(OnibusId(1), "ABC1D23", 42).unwrap();
    let viagem = Viagem::new(
        ViagemId(1),
        ItinerarioId(1),
        &onibus,
        UNIX_EPOCH + Duration::from_secs(2_000_000_000),
    );
    repositorio.salvar(Passagem::new(PassagemId(1), passageiro.id(), &viagem, 12).unwrap());

    let passagem = buscar(&repositorio, PassagemId(1)).unwrap();
    assert_eq!(passagem.passageiro_id(), passageiro.id());
    assert_eq!(passagem.viagem_id(), viagem.id());
    assert_eq!(passagem.assento(), 12);
    assert_eq!(
        buscar(&repositorio, PassagemId(9)).unwrap_err(),
        Erro::NaoEncontrado(PassagemId(9))
    );
}
