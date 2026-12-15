//! Núcleo do ARA 532 — Jardinagem.
//! Regas ajustadas pela estação (hemisfério sul), umidade estimada do
//! solo, calendário de semeadura. Determinístico, só std, sem rede.

use std::fmt;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 5320;

/// Data civil simples com aritmética de dias (algoritmo de Hinnant).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Data {
    pub ano: i32,
    pub mes: u32,
    pub dia: u32,
}

impl Data {
    pub fn nova(ano: i32, mes: u32, dia: u32) -> Result<Data, String> {
        if !(1..=12).contains(&mes) || dia < 1 || dia > Self::dias_no_mes(ano, mes) {
            return Err(format!("data inválida: {ano}-{mes:02}-{dia:02}"));
        }
        Ok(Data { ano, mes, dia })
    }

    pub fn dias_no_mes(ano: i32, mes: u32) -> u32 {
        match mes {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0 {
                    29
                } else {
                    28
                }
            }
            _ => 0,
        }
    }

    pub fn parse(texto: &str) -> Result<Data, String> {
        let p: Vec<&str> = texto.trim().split('-').collect();
        if p.len() != 3 {
            return Err(format!("data fora do formato AAAA-MM-DD: {texto}"));
        }
        let ano: i32 = p[0].parse().map_err(|_| format!("ano inválido: {texto}"))?;
        let mes: u32 = p[1].parse().map_err(|_| format!("mês inválido: {texto}"))?;
        let dia: u32 = p[2].parse().map_err(|_| format!("dia inválido: {texto}"))?;
        Data::nova(ano, mes, dia)
    }

    /// Dias desde 1970-01-01.
    pub fn para_dias(&self) -> i64 {
        let y = if self.mes <= 2 { self.ano - 1 } else { self.ano } as i64;
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = ((self.mes + 9) % 12) as i64;
        let doy = (153 * mp + 2) / 5 + self.dia as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    pub fn de_dias(z: i64) -> Data {
        let z = z + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Data {
            ano: (if mes <= 2 { y + 1 } else { y }) as i32,
            mes,
            dia,
        }
    }

    pub fn somar(&self, dias: i64) -> Data {
        Data::de_dias(self.para_dias() + dias)
    }

    /// self - outro, em dias.
    pub fn diferenca(&self, outro: Data) -> i64 {
        self.para_dias() - outro.para_dias()
    }
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.ano, self.mes, self.dia)
    }
}

pub fn data_demo() -> Data {
    Data { ano: 2026, mes: 12, dia: 15 }
}

/// Estação no hemisfério sul e fator sobre o intervalo de rega:
/// verão seca mais rápido (intervalo menor), inverno o contrário.
pub fn estacao(mes: u32) -> (&'static str, f64) {
    match mes {
        12 | 1 | 2 => ("verão", 0.7),
        3 | 4 | 5 => ("outono", 1.0),
        6 | 7 | 8 => ("inverno", 1.4),
        _ => ("primavera", 0.85),
    }
}

#[derive(Clone, Debug)]
pub struct Planta {
    pub nome: String,
    pub especie: String,
    pub ultima_rega: Data,
    pub intervalo_base_dias: u32,
    pub sol_horas: f64,
    pub vaso_litros: f64,
    pub canteiro: String,
}

#[derive(Clone, Debug)]
pub struct AnalisePlanta {
    pub planta: Planta,
    pub intervalo_ajustado: u32,
    pub dias_desde_rega: i64,
    pub proxima_rega: Data,
    pub dias_para_rega: i64,
    pub umidade_pct: i64,
    pub volume_ml: i64,
    pub estado: &'static str,
}

pub fn analisar_planta(p: &Planta, hoje: Data) -> AnalisePlanta {
    let (_, fator) = estacao(hoje.mes);
    let intervalo = ((p.intervalo_base_dias as f64 * fator).round() as u32).max(1);
    let desde = hoje.diferenca(p.ultima_rega).max(0);
    let proxima = p.ultima_rega.somar(intervalo as i64);
    let para = proxima.diferenca(hoje);
    // Decaimento exponencial: no dia da rega ≈ 33% de umidade.
    let umidade = (100.0 * (-(desde as f64) / (intervalo as f64 * 0.9)).exp()).round() as i64;
    let estado = if para < 0 {
        "atrasada"
    } else if para == 0 {
        "regar hoje"
    } else if para <= 1 {
        "regar amanhã"
    } else {
        "tranquila"
    };
    AnalisePlanta {
        planta: p.clone(),
        intervalo_ajustado: intervalo,
        dias_desde_rega: desde,
        proxima_rega: proxima,
        dias_para_rega: para,
        umidade_pct: umidade.clamp(0, 100),
        volume_ml: ((p.vaso_litros * 150.0) / 10.0).round() as i64 * 10,
        estado,
    }
}

#[derive(Clone, Debug)]
pub struct Analise {
    pub data: Data,
    pub estacao: &'static str,
    pub plantas: Vec<AnalisePlanta>,
    pub agua_total_ml: i64,
    pub precisam_hoje: usize,
}

pub fn analisar(plantas: &[Planta], hoje: Data) -> Analise {
    let mut lista: Vec<AnalisePlanta> = plantas.iter().map(|p| analisar_planta(p, hoje)).collect();
    lista.sort_by_key(|a| a.dias_para_rega);
    let precisam = lista.iter().filter(|a| a.dias_para_rega <= 0).count();
    let agua: i64 = lista
        .iter()
        .filter(|a| a.dias_para_rega <= 0)
        .map(|a| a.volume_ml)
        .sum();
    Analise {
        data: hoje,
        estacao: estacao(hoje.mes).0,
        plantas: lista,
        agua_total_ml: agua,
        precisam_hoje: precisam,
    }
}

/// CSV com ';': nome;especie;ultima_rega;intervalo_dias;sol_horas;vaso_litros;canteiro
pub fn carregar_csv(texto: &str) -> Result<Vec<Planta>, String> {
    let mut plantas = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') || linha.starts_with("nome;") {
            continue;
        }
        let c: Vec<&str> = linha.split(';').map(|s| s.trim()).collect();
        if c.len() != 7 {
            return Err(format!("linha {}: esperadas 7 colunas separadas por ';'", i + 1));
        }
        plantas.push(Planta {
            nome: c[0].to_string(),
            especie: c[1].to_string(),
            ultima_rega: Data::parse(c[2])?,
            intervalo_base_dias: c[3]
                .parse()
                .map_err(|_| format!("linha {}: intervalo inválido", i + 1))?,
            sol_horas: c[4]
                .replace(',', ".")
                .parse()
                .map_err(|_| format!("linha {}: sol inválido", i + 1))?,
            vaso_litros: c[5]
                .replace(',', ".")
                .parse()
                .map_err(|_| format!("linha {}: vaso inválido", i + 1))?,
            canteiro: c[6].to_string(),
        });
    }
    if plantas.is_empty() {
        return Err("nenhuma planta no arquivo".to_string());
    }
    Ok(plantas)
}

pub const EXEMPLO_CSV: &str = "\
nome;especie;ultima_rega;intervalo_dias;sol_horas;vaso_litros;canteiro
Tomate cereja;Solanum lycopersicum;2026-12-14;3;7;10;A1
Manjericão;Ocimum basilicum;2026-12-14;2;6;3;A2
Alface crespa;Lactuca sativa;2026-12-12;2;4;5;A3
Alecrim;Salvia rosmarinus;2026-12-08;7;8;4;B1
Morango;Fragaria x ananassa;2026-12-14;3;6;6;B2
Pimentão;Capsicum annuum;2026-12-14;4;7;8;B3
";

pub fn demo() -> Analise {
    analisar(&carregar_csv(EXEMPLO_CSV).expect("exemplo válido"), data_demo())
}

/// Calendário de semeadura (clima subtropical, hemisfério sul).
pub struct Semeadura {
    pub cultura: &'static str,
    pub meses: &'static [u32],
    pub germinacao_dias: (u32, u32),
    pub colheita_dias: u32,
    pub sol_min_horas: u32,
}

pub const SEMEADURAS: &[Semeadura] = &[
    Semeadura { cultura: "Tomate", meses: &[8, 9, 10, 2, 3], germinacao_dias: (6, 12), colheita_dias: 80, sol_min_horas: 6 },
    Semeadura { cultura: "Alface", meses: &[2, 3, 4, 5, 8, 9, 10], germinacao_dias: (4, 7), colheita_dias: 45, sol_min_horas: 4 },
    Semeadura { cultura: "Manjericão", meses: &[9, 10, 11, 12, 1, 2], germinacao_dias: (5, 10), colheita_dias: 40, sol_min_horas: 5 },
    Semeadura { cultura: "Cenoura", meses: &[2, 3, 4, 5, 6, 7, 8], germinacao_dias: (10, 20), colheita_dias: 75, sol_min_horas: 5 },
    Semeadura { cultura: "Morango", meses: &[3, 4, 5], germinacao_dias: (14, 30), colheita_dias: 90, sol_min_horas: 6 },
    Semeadura { cultura: "Pimentão", meses: &[8, 9, 10, 11], germinacao_dias: (8, 14), colheita_dias: 90, sol_min_horas: 6 },
    Semeadura { cultura: "Couve", meses: &[2, 3, 4, 8, 9, 10], germinacao_dias: (4, 8), colheita_dias: 60, sol_min_horas: 5 },
    Semeadura { cultura: "Abobrinha", meses: &[9, 10, 11, 12, 1], germinacao_dias: (4, 8), colheita_dias: 50, sol_min_horas: 6 },
    Semeadura { cultura: "Alecrim", meses: &[3, 4, 9, 10], germinacao_dias: (15, 25), colheita_dias: 120, sol_min_horas: 6 },
    Semeadura { cultura: "Rúcula", meses: &[3, 4, 5, 6, 7, 8, 9], germinacao_dias: (3, 6), colheita_dias: 35, sol_min_horas: 4 },
];

pub fn semear_no_mes(mes: u32) -> Result<Vec<&'static Semeadura>, String> {
    if !(1..=12).contains(&mes) {
        return Err(format!("mês inválido: {mes}"));
    }
    Ok(SEMEADURAS.iter().filter(|s| s.meses.contains(&mes)).collect())
}

pub fn escapar_json(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn analise_json(a: &Analise) -> String {
    let plantas: Vec<String> = a
        .plantas
        .iter()
        .map(|p| {
            format!(
                "{{\"nome\":\"{}\",\"especie\":\"{}\",\"canteiro\":\"{}\",\"ultima_rega\":\"{}\",\"intervalo_ajustado\":{},\"dias_desde_rega\":{},\"proxima_rega\":\"{}\",\"dias_para_rega\":{},\"umidade_pct\":{},\"volume_ml\":{},\"sol_horas\":{},\"vaso_litros\":{},\"estado\":\"{}\"}}",
                escapar_json(&p.planta.nome),
                escapar_json(&p.planta.especie),
                escapar_json(&p.planta.canteiro),
                p.planta.ultima_rega,
                p.intervalo_ajustado,
                p.dias_desde_rega,
                p.proxima_rega,
                p.dias_para_rega,
                p.umidade_pct,
                p.volume_ml,
                p.planta.sol_horas,
                p.planta.vaso_litros,
                p.estado
            )
        })
        .collect();
    format!(
        "{{\"data\":\"{}\",\"estacao\":\"{}\",\"precisam_hoje\":{},\"agua_total_ml\":{},\"plantas\":[{}]}}",
        a.data,
        a.estacao,
        a.precisam_hoje,
        a.agua_total_ml,
        plantas.join(",")
    )
}

pub fn semeadura_json(mes: u32) -> Result<String, String> {
    let lista = semear_no_mes(mes)?;
    let itens: Vec<String> = lista
        .iter()
        .map(|s| {
            format!(
                "{{\"cultura\":\"{}\",\"germinacao_dias\":[{},{}],\"colheita_dias\":{},\"sol_min_horas\":{}}}",
                s.cultura, s.germinacao_dias.0, s.germinacao_dias.1, s.colheita_dias, s.sol_min_horas
            )
        })
        .collect();
    Ok(format!(
        "{{\"mes\":{},\"estacao\":\"{}\",\"culturas\":[{}]}}",
        mes,
        estacao(mes).0,
        itens.join(",")
    ))
}
