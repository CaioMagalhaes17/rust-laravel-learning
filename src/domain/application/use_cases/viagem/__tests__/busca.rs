use std::time::{Duration, UNIX_EPOCH};

use super::{Erro, buscar};
use crate::domain::application::repositories::{ViagemEmMemoria, ViagemRepository};
use crate::domain::enterprise::entities::{ItinerarioId, Onibus, OnibusId, Viagem, ViagemId};

#[test]
fn busca_viagem_salva_e_rejeita_id_inexistente() {
    let mut repositorio = ViagemEmMemoria::new();
    let onibus = Onibus::new(OnibusId(1), "ABC1D23", 42).unwrap();
    let partida = UNIX_EPOCH + Duration::from_secs(2_000_000_000);
    repositorio.salvar(Viagem::new(ViagemId(1), ItinerarioId(1), &onibus, partida));

    let viagem = buscar(&repositorio, ViagemId(1)).unwrap();
    assert_eq!(viagem.onibus_id(), onibus.id());
    assert_eq!(viagem.partida(), partida);
    assert_eq!(
        buscar(&repositorio, ViagemId(9)).unwrap_err(),
        Erro::NaoEncontrado(ViagemId(9))
    );
}
