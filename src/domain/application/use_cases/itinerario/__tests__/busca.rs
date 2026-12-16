use super::{Erro, buscar};
use crate::domain::application::repositories::{ItinerarioEmMemoria, ItinerarioRepository};
use crate::domain::enterprise::entities::{CidadeId, Itinerario, ItinerarioId};

#[test]
fn busca_itinerario_salvo_e_rejeita_id_inexistente() {
    let mut repositorio = ItinerarioEmMemoria::new();
    let cidades = vec![CidadeId(1), CidadeId(2)];
    repositorio.salvar(Itinerario::new(ItinerarioId(1), cidades.clone()).unwrap());

    assert_eq!(
        buscar(&repositorio, ItinerarioId(1)).unwrap().cidades(),
        cidades.as_slice()
    );
    assert_eq!(
        buscar(&repositorio, ItinerarioId(9)).unwrap_err(),
        Erro::NaoEncontrado(ItinerarioId(9))
    );
}
