use super::{Erro, buscar};
use crate::domain::application::repositories::{OnibusEmMemoria, OnibusRepository};
use crate::domain::enterprise::entities::{Onibus, OnibusId};

#[test]
fn busca_onibus_salvo_e_rejeita_id_inexistente() {
    let mut repositorio = OnibusEmMemoria::new();
    repositorio.salvar(Onibus::new(OnibusId(1), "ABC1D23", 42).unwrap());

    let encontrado = buscar(&repositorio, OnibusId(1)).unwrap();
    assert_eq!(encontrado.placa(), "ABC1D23");
    assert_eq!(encontrado.capacidade(), 42);
    assert_eq!(
        buscar(&repositorio, OnibusId(2)).unwrap_err(),
        Erro::NaoEncontrado(OnibusId(2))
    );
}
