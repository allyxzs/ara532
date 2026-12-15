use ara532::grafico::grafico_svg;
use ara532::nucleo::{
    analisar, carregar_csv, data_demo, demo, estacao, semear_no_mes, Data, EXEMPLO_CSV,
};
use ara532::web::{pagina, servir_listener};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn datas_ida_e_volta() {
    for texto in ["2026-12-15", "2024-02-29", "2000-01-01", "2027-01-20"] {
        let d = Data::parse(texto).unwrap();
        assert_eq!(Data::de_dias(d.para_dias()), d);
        assert_eq!(d.to_string(), texto);
    }
    assert_eq!(Data::parse("2026-12-15").unwrap().somar(17).to_string(), "2027-01-01");
    assert!(Data::parse("2026-02-30").is_err());
    assert!(Data::parse("15/12/2026").is_err());
}

#[test]
fn estacoes_do_sul() {
    assert_eq!(estacao(12), ("verão", 0.7));
    assert_eq!(estacao(7), ("inverno", 1.4));
    assert_eq!(estacao(10).0, "primavera");
}

#[test]
fn demo_valores_conferidos() {
    let a = demo();
    assert_eq!(a.data, data_demo());
    assert_eq!(a.estacao, "verão");
    assert_eq!(a.plantas.len(), 6);
    assert_eq!(a.precisam_hoje, 3);
    assert_eq!(a.agua_total_ml, 1800);
    let alface = &a.plantas[0];
    assert_eq!(alface.planta.nome, "Alface crespa");
    assert_eq!(alface.estado, "atrasada");
    assert_eq!(alface.dias_para_rega, -2);
    assert_eq!(alface.umidade_pct, 4);
    let pimentao = a.plantas.iter().find(|p| p.planta.nome == "Pimentão").unwrap();
    assert_eq!(pimentao.estado, "tranquila");
    assert_eq!(pimentao.umidade_pct, 69);
    assert_eq!(pimentao.volume_ml, 1200);
}

#[test]
fn intervalo_ajusta_pela_estacao() {
    let plantas = carregar_csv(EXEMPLO_CSV).unwrap();
    let inverno = analisar(&plantas, Data::parse("2026-07-15").unwrap());
    let alecrim = inverno.plantas.iter().find(|p| p.planta.nome == "Alecrim").unwrap();
    assert_eq!(alecrim.intervalo_ajustado, 10); // 7 × 1,4 ≈ 10
    let verao = demo();
    let alecrim = verao.plantas.iter().find(|p| p.planta.nome == "Alecrim").unwrap();
    assert_eq!(alecrim.intervalo_ajustado, 5); // 7 × 0,7 ≈ 5
}

#[test]
fn csv_exemplo_igual_embutido() {
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/plantas.csv");
    let texto = std::fs::read_to_string(caminho).unwrap();
    assert_eq!(texto, EXEMPLO_CSV);
    assert!(carregar_csv("nome;especie\nX;Y").is_err());
    assert!(carregar_csv("").is_err());
}

#[test]
fn semeadura_por_mes() {
    let dezembro: Vec<&str> = semear_no_mes(12).unwrap().iter().map(|s| s.cultura).collect();
    assert_eq!(dezembro, ["Manjericão", "Abobrinha"]);
    assert!(semear_no_mes(13).is_err());
    assert!(semear_no_mes(0).is_err());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(None), grafico_svg(None));
    assert!(grafico_svg(None).contains("A3 · Alface crespa"));
    assert!(grafico_svg(None).contains("4%"));
}

#[test]
fn pagina_e_canteiro() {
    let html = pagina();
    assert!(html.contains("Canteiro da Família"));
    assert!(html.contains("plaquinha"));
    assert!(html.contains("Tomate cereja"));
    assert!(html.contains("127.0.0.1:5320"));
}

fn pedir(porta: u16, rota: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    write!(s, "GET {rota} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_semear() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servir_listener(listener));
    let health = pedir(porta, "/api/health");
    assert!(health.contains("200 OK") && health.contains("\"ara532\""), "{health}");
    let demo = pedir(porta, "/api/demo");
    assert!(demo.contains("\"agua_total_ml\":1800"), "{demo}");
    let semear = pedir(porta, "/api/semear?mes=12");
    assert!(semear.contains("Abobrinha"), "{semear}");
    let erro = pedir(porta, "/api/semear?mes=99");
    assert!(erro.contains("400"), "{erro}");
    let pagina = pedir(porta, "/");
    assert!(pagina.contains("Canteiro"), "len={} fim={:?}", pagina.len(), &pagina[pagina.len().saturating_sub(80)..]);
}
