use std::time::{Duration, UNIX_EPOCH};

use super::{
    Cidade, CidadeId, ErroCidade, ErroItinerario, ErroOnibus, ErroPassageiro, ErroPassagem, Itinerario, ItinerarioId,
    Onibus, OnibusId, Passageiro, PassageiroId, Passagem, PassagemId, Viagem, ViagemId,
};

#[test]
fn onibus_exige_placa_e_capacidade_positiva() {
    let id = OnibusId(1);
    assert_eq!(Onibus::new(id, "  ", 42).unwrap_err(), ErroOnibus::PlacaVazia);
    assert_eq!(Onibus::new(id, "ABC1D23", 0).unwrap_err(), ErroOnibus::CapacidadeZero);

    let onibus = Onibus::new(id, " ABC1D23 ", 42).unwrap();
    assert_eq!(onibus.id(), id);
    assert_eq!(onibus.placa(), "ABC1D23");
    assert_eq!(onibus.capacidade(), 42);
}

#[test]
fn cidade_e_passageiro_exigem_nome() {
    assert_eq!(Cidade::new(CidadeId(1), " ").unwrap_err(), ErroCidade);
    assert_eq!(Passageiro::new(PassageiroId(1), " ").unwrap_err(), ErroPassageiro);
    assert_eq!(Cidade::new(CidadeId(1), " São Paulo ").unwrap().nome(), "São Paulo");
    assert_eq!(Passageiro::new(PassageiroId(1), " Ana ").unwrap().nome(), "Ana");
}

#[test]
fn itinerario_preserva_a_ordem_e_rejeita_paradas_invalidas() {
    let id = ItinerarioId(1);
    let origem = Cidade::new(CidadeId(1), "Belo Horizonte").unwrap();
    let parada = Cidade::new(CidadeId(2), "Juiz de Fora").unwrap();
    let destino = Cidade::new(CidadeId(3), "Rio de Janeiro").unwrap();

    assert_eq!(
        Itinerario::new(id, vec![origem.id()]).unwrap_err(),
        ErroItinerario::CidadesInsuficientes
    );
    assert_eq!(
        Itinerario::new(id, vec![origem.id(), parada.id(), parada.id()]).unwrap_err(),
        ErroItinerario::CidadeConsecutivaRepetida
    );

    let cidades = [origem.id(), parada.id(), destino.id()];
    let itinerario = Itinerario::new(id, cidades.to_vec()).unwrap();
    assert_eq!(itinerario.cidades(), cidades.as_slice());
}

#[test]
fn passagem_vincula_passageiro_e_viagem_e_respeita_o_limite_de_assentos() {
    let passageiro = Passageiro::new(PassageiroId(1), "Ana").unwrap();
    let onibus = Onibus::new(OnibusId(1), "ABC1D23", 42).unwrap();
    let itinerario = Itinerario::new(ItinerarioId(1), vec![CidadeId(1), CidadeId(2)]).unwrap();
    let partida = UNIX_EPOCH + Duration::from_secs(2_000_000_000);
    let viagem = Viagem::new(ViagemId(1), itinerario.id(), &onibus, partida);
    assert_eq!(viagem.itinerario_id(), itinerario.id());
    assert_eq!(viagem.onibus_id(), onibus.id());
    assert_eq!(viagem.partida(), partida);

    let id = PassagemId(1);
    for assento in [0, 43] {
        assert_eq!(
            Passagem::emitir(id, passageiro.id(), &viagem, assento).unwrap_err(),
            ErroPassagem {
                assento,
                capacidade: 42,
            }
        );
    }

    for assento in [1, 42] {
        let passagem = Passagem::emitir(id, passageiro.id(), &viagem, assento).unwrap();
        assert_eq!(passagem.id(), id);
        assert_eq!(passagem.passageiro_id(), passageiro.id());
        assert_eq!(passagem.viagem_id(), viagem.id());
        assert_eq!(passagem.assento(), assento);
    }
}
