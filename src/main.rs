//! CLI do ARA 532 — Jardinagem.

use ara532::grafico::grafico_svg;
use ara532::nucleo::{
    analisar, carregar_csv, data_demo, demo, semear_no_mes, Analise, Data, EXEMPLO_CSV, PORTA,
    VERSAO,
};
use ara532::web::servir;
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 532 · Jardinagem — canteiro local e privado

Uso: ara532 <comando> [opções]
  demo                        canteiro de exemplo (data fixa, offline)
  regas [arquivo.csv] [--data AAAA-MM-DD]
                              plano de rega do seu CSV (padrão: exemplo)
  semear --mes N              o que semear no mês (hemisfério sul)
  grafico [arquivo.svg]       gráfico SVG da umidade (padrão assets/grafico.svg)
  serve [--porta N]           interface web em 127.0.0.1 (padrão 5320)
  --version | --help
";

fn imprimir(a: &Analise) {
    println!(
        "ARA 532 · Jardinagem — canteiro em {} ({})",
        a.data, a.estacao
    );
    for p in &a.plantas {
        println!(
            "  {} {:<16} última {}  próxima {}  ({:+} d, {})  umidade {}%  ≈ {} ml",
            p.planta.canteiro,
            p.planta.nome,
            p.planta.ultima_rega,
            p.proxima_rega,
            p.dias_para_rega,
            p.estado,
            p.umidade_pct,
            p.volume_ml
        );
    }
    println!(
        "Hoje: {} planta(s) pedindo água, ≈ {} ml no total.",
        a.precisam_hoje, a.agua_total_ml
    );
    println!("Confira a terra com o dedo antes de regar.");
}

fn valor_opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == nome)
        .map(|w| w[1].clone())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => print!("{AJUDA}"),
        "--version" | "-V" => println!("ara532 {VERSAO}"),
        "demo" => imprimir(&demo()),
        "regas" => {
            let hoje = match valor_opcao(resto, "--data") {
                Some(d) => Data::parse(&d)?,
                None => data_demo(),
            };
            let arquivo = resto.iter().find(|a| !a.starts_with("--") && Data::parse(a).is_err());
            let texto = match arquivo {
                Some(caminho) => std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não li {caminho}: {e}"))?,
                None => EXEMPLO_CSV.to_string(),
            };
            imprimir(&analisar(&carregar_csv(&texto)?, hoje));
        }
        "semear" => {
            let mes: u32 = valor_opcao(resto, "--mes")
                .ok_or("uso: ara532 semear --mes N")?
                .parse()
                .map_err(|_| "mês inválido".to_string())?;
            let lista = semear_no_mes(mes)?;
            println!("Semear no mês {mes} ({}):", ara532::nucleo::estacao(mes).0);
            for s in lista {
                println!(
                    "  {:<12} germina em {}–{} d · colhe em ~{} d · sol ≥ {} h/dia",
                    s.cultura, s.germinacao_dias.0, s.germinacao_dias.1, s.colheita_dias,
                    s.sol_min_horas
                );
            }
        }
        "grafico" => {
            let destino = resto.first().cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            if let Some(pai) = std::path::Path::new(&destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(&destino, grafico_svg(None)).map_err(|e| e.to_string())?;
            println!("gráfico gravado em {destino}");
        }
        "serve" => {
            let porta: u16 = match valor_opcao(resto, "--porta") {
                Some(p) => p.parse().map_err(|_| "porta inválida".to_string())?,
                None => PORTA,
            };
            servir(porta).map_err(|e| e.to_string())?;
        }
        outro => return Err(format!("comando desconhecido: {outro}\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
