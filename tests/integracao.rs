//! Testes de integração do ARA 963: núcleo de Hebb, demo
//! determinística, gráfico e rotas do servidor (sem socket).

use ara963::grafico::grafico_svg;
use ara963::rede::{
    estimulos_demo, hebb, relatorio, resultado_demo, resultado_json, simular_json, Rede,
};
use ara963::web::rotear;

#[test]
fn hebb_fortalece_quem_dispara_junto() {
    assert!(hebb(0.5, 0.9, 0.9, 0.12) > 0.5);
}

#[test]
fn hebb_enfraquece_sinais_opostos() {
    assert!(hebb(0.5, 0.9, -0.9, 0.12) < 0.5);
}

#[test]
fn hebb_respeita_o_teto() {
    assert_eq!(hebb(0.99, 1.0, 1.0, 1.0), 1.0);
    assert_eq!(hebb(-0.99, 1.0, -1.0, 1.0), -1.0);
}

#[test]
fn demo_e_deterministica_e_tem_disparos() {
    let a = resultado_demo();
    let b = resultado_demo();
    assert_eq!(a.atividade, b.atividade);
    assert_eq!(a.disparos.len(), 6);
    assert!(a.disparos.iter().sum::<usize>() > 0);
    assert_eq!(a.atividade.len(), estimulos_demo().len());
    assert!(a.atividade.iter().flatten().all(|v| *v > -1.0 && *v < 1.0));
}

#[test]
fn via_visual_aprende_na_demo() {
    // Retina -> V1 dispara junto em quase todos os passos: fortalece.
    let r = resultado_demo();
    let retina_v1 = r
        .pesos
        .iter()
        .find(|p| p.de == "Retina" && p.para == "V1")
        .unwrap();
    assert!(retina_v1.final_ > retina_v1.inicial);
}

#[test]
fn eta_zero_so_deixa_o_decaimento() {
    let r = Rede::demo().simular(&estimulos_demo(), 0.0).unwrap();
    for p in &r.pesos {
        assert!(p.final_.abs() <= p.inicial.abs());
    }
}

#[test]
fn entradas_invalidas_sao_recusadas() {
    let rede = Rede::demo();
    assert!(rede.simular(&estimulos_demo(), 1.5).is_err());
    assert!(rede.simular(&[], 0.1).is_err());
    assert!(rede.simular(&[vec![0.5, 0.5]], 0.1).is_err());
    assert!(rede.simular(&[vec![2.0, 0.0, 0.0, 0.0, 0.0, 0.0]], 0.1).is_err());
}

#[test]
fn json_de_entrada_e_saida() {
    let r = simular_json("{\"eta\":0.2,\"estimulos\":[[0.9,0,0,0,0.2,0],[0,0,0,0.2,0,0.4]]}")
        .unwrap();
    assert_eq!(r.atividade.len(), 2);
    let json = resultado_json(&r);
    assert!(json.contains("\"simulacao\":true"));
    assert!(json.contains("\"neuronios\""));
    assert!(simular_json("{\"eta\":0.2}").is_err());
    assert!(simular_json("{\"estimulos\":[[1,2]]}").is_err());
}

#[test]
fn relatorio_rotula_a_simulacao() {
    let texto = relatorio(&resultado_demo());
    assert!(texto.contains("SIMULAÇÃO ROTULADA"));
    assert!(texto.contains("disparos:"));
    assert!(texto.contains("Retina -> V1"));
}

#[test]
fn grafico_e_deterministico() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.starts_with("<svg"));
    assert!(a.contains("simulação rotulada"));
    assert!(a.contains("Hipocampo"));
}

#[test]
fn rotas_do_servidor() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara963\""));
    assert!(corpo.contains("\"porta\":9630"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"disparos\""));

    let (status, _, corpo) = rotear(
        "POST",
        "/api/simular",
        "{\"eta\":0.1,\"estimulos\":[[0.9,0,0,0,0.2,0]]}",
    );
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"atividade\""));

    let (status, _, _) = rotear("POST", "/api/simular", "{}");
    assert_eq!(status, "400 Bad Request");

    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("Lâmina nº 963"));

    assert_eq!(rotear("GET", "/nada", "").0, "404 Not Found");
    assert_eq!(rotear("DELETE", "/api/demo", "").0, "405 Method Not Allowed");
}
