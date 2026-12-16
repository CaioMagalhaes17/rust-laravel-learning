use super::{Erro, buscar};
use crate::domain::application::repositories::{CidadeEmMemoria, CidadeRepository};
use crate::domain::enterprise::entities::{Cidade, CidadeId};

#[test]
fn busca_cidade_salva_e_rejeita_id_inexistente() {
    let mut repositorio = CidadeEmMemoria::new();
    repositorio.salvar(Cidade::new(CidadeId(1), "Belo Horizonte").unwrap());

    assert_eq!(buscar(&repositorio, CidadeId(1)).unwrap().nome(), "Belo Horizonte");
    assert_eq!(
        buscar(&repositorio, CidadeId(9)).unwrap_err(),
        Erro::NaoEncontrado(CidadeId(9))
    );
}
