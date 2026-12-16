use super::{Erro, buscar};
use crate::domain::application::repositories::{PassageiroEmMemoria, PassageiroRepository};
use crate::domain::enterprise::entities::{Passageiro, PassageiroId};

#[test]
fn busca_passageiro_salvo_e_rejeita_id_inexistente() {
    let mut repositorio = PassageiroEmMemoria::new();
    repositorio.salvar(Passageiro::new(PassageiroId(1), "Ana").unwrap());

    assert_eq!(buscar(&repositorio, PassageiroId(1)).unwrap().nome(), "Ana");
    assert_eq!(
        buscar(&repositorio, PassageiroId(9)).unwrap_err(),
        Erro::NaoEncontrado(PassageiroId(9))
    );
}
