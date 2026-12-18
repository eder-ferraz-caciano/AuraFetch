//! Expressões cron de 5 campos (minuto, hora, dia, mês, dia da semana): valida, descreve em
//! português e calcula as próximas execuções no horário local.

use chrono::{DateTime, Datelike, Duration, Local, TimeZone, Timelike};

// #region Tipos
/// Os atalhos da tela: (rótulo, expressão).
pub const ATALHOS: [(&str, &str); 8] = [
    ("Cada minuto", "* * * * *"),
    ("A cada 5 min", "*/5 * * * *"),
    ("A cada 30 min", "*/30 * * * *"),
    ("A cada hora", "0 * * * *"),
    ("Todo dia às 9h", "0 9 * * *"),
    ("Seg a sex às 9h", "0 9 * * 1-5"),
    ("Dia 1º à meia-noite", "0 0 1 * *"),
    ("Domingo à meia-noite", "0 0 * * 0"),
];

/// Uma expressão já lida: os valores permitidos de cada campo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cron {
    minutos: Vec<bool>,
    horas: Vec<bool>,
    dias: Vec<bool>,
    meses: Vec<bool>,
    semana: Vec<bool>,
    dia_livre: bool,
    semana_livre: bool,
    campos: [String; 5],
}

const NOMES_MES: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];
const NOMES_SEMANA: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
const MESES_PT: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];
/// Os atalhos `@` do crontab e a expressão de 5 campos de cada um.
const MACROS: [(&str, &str); 7] = [
    ("@yearly", "0 0 1 1 *"),
    ("@annually", "0 0 1 1 *"),
    ("@monthly", "0 0 1 * *"),
    ("@weekly", "0 0 * * 0"),
    ("@daily", "0 0 * * *"),
    ("@midnight", "0 0 * * *"),
    ("@hourly", "0 * * * *"),
];
/// O aviso do @reboot, que não tem horário.
pub const REBOOT: &str = "@reboot roda uma vez, quando o sistema (ou o serviço cron) inicia: não tem horário nem próximas execuções.";
const DIAS_PT: [&str; 7] = [
    "domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado",
];
// #endregion

// #region Leitura
// Lê e valida a expressão
pub fn ler(expressao: &str) -> Result<Cron, String> {
    let expressao = expressao.trim();
    if expressao.starts_with('@') {
        if expressao.eq_ignore_ascii_case("@reboot") {
            return Err(REBOOT.into());
        }
        return match MACROS
            .iter()
            .find(|(m, _)| m.eq_ignore_ascii_case(expressao))
        {
            Some((_, cinco)) => ler(cinco),
            None => Err(format!(
                "Atalho desconhecido: {} (use @yearly, @monthly, @weekly, @daily, @hourly ou @reboot).",
                crate::compartilhado::texto::valor(&expressao),
            )),
        };
    }
    let campos: Vec<&str> = expressao.split_whitespace().collect();
    if campos.len() != 5 {
        return Err(format!(
            "A expressão precisa de 5 campos: minuto, hora, dia, mês e dia da semana (tem {}).",
            campos.len()
        ));
    }
    // Na ordem dos campos, para o erro apontar o primeiro campo errado
    let minutos = campo(campos[0], 0, 59, &[], "minuto")?;
    let horas = campo(campos[1], 0, 23, &[], "hora")?;
    let dias = campo(campos[2], 1, 31, &[], "dia")?;
    let meses = campo(campos[3], 1, 12, &NOMES_MES, "mês")?;
    let mut semana = campo(campos[4], 0, 7, &NOMES_SEMANA, "dia da semana")?;
    if semana[7] {
        semana[0] = true;
    }
    Ok(Cron {
        minutos,
        horas,
        dias,
        meses,
        semana,
        dia_livre: campos[2] == "*",
        semana_livre: campos[4] == "*",
        campos: std::array::from_fn(|i| campos[i].to_string()),
    })
}

// Os valores permitidos de um campo (*, */n, a-b, a-b/n, listas e nomes)
fn campo(
    texto: &str,
    minimo: u32,
    maximo: u32,
    nomes: &[&str],
    nome: &str,
) -> Result<Vec<bool>, String> {
    let mut permitidos = vec![false; maximo as usize + 1];
    for parte in texto.split(',') {
        let (faixa, passo) = match parte.split_once('/') {
            Some((f, p)) => (
                f,
                p.parse::<u32>().ok().filter(|p| *p > 0).ok_or_else(|| {
                    format!(
                        "Passo inválido no {nome}: {}",
                        crate::compartilhado::texto::valor(p)
                    )
                })?,
            ),
            None => (parte, 1),
        };
        let (inicio, fim) = if faixa == "*" {
            (minimo, maximo)
        } else if let Some((a, b)) = faixa.split_once('-') {
            (
                valor(a, nomes, minimo, nome)?,
                valor(b, nomes, minimo, nome)?,
            )
        } else {
            let v = valor(faixa, nomes, minimo, nome)?;
            (v, if passo > 1 { maximo } else { v })
        };
        if inicio < minimo || fim > maximo {
            return Err(format!(
                "Valor fora da faixa no {nome}: {parte} (vai de {minimo} a {maximo})."
            ));
        }
        if inicio > fim {
            return Err(format!(
                "Faixa invertida no {nome}: {parte} (o início precisa ser menor que o fim)."
            ));
        }
        for v in (inicio..=fim).step_by(passo as usize) {
            permitidos[v as usize] = true;
        }
    }
    Ok(permitidos)
}

// Um número ou nome (JAN, MON...)
fn valor(texto: &str, nomes: &[&str], minimo: u32, campo: &str) -> Result<u32, String> {
    if let Some(i) = nomes.iter().position(|n| n.eq_ignore_ascii_case(texto)) {
        return Ok(i as u32 + minimo);
    }
    texto.parse().map_err(|_| {
        format!(
            "Valor inválido no {campo}: \"{}\" não é um número.",
            crate::compartilhado::texto::valor(texto)
        )
    })
}
// #endregion

// #region Descrição
impl Cron {
    // A expressão por extenso
    pub fn descrever(&self) -> String {
        let [m, h, d, mes, s] = &self.campos;
        let quando_hora = match (m.as_str(), h.as_str()) {
            ("*", "*") => "a cada minuto".to_string(),
            (m, "*") if m.starts_with("*/") => format!("a cada {} minutos", &m[2..]),
            (m, "*") => format!("{} de cada hora", minutos_pt(m)),
            (m, h) if m.parse::<u32>().is_ok() && h.parse::<u32>().is_ok() => {
                format!("às {:0>2}:{:0>2}", h, m)
            }
            (m, h) if m.starts_with("*/") || m == "*" => {
                let cada = if m == "*" {
                    "a cada minuto".to_string()
                } else {
                    format!("a cada {} minutos", &m[2..])
                };
                // Com passo de minutos a última execução da faixa é 17:45, não 17h
                let passo: u32 = m
                    .strip_prefix("*/")
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(1);
                format!("{cada}, {}", horas_pt(h, Some(59 - 59 % passo.max(1))))
            }
            (m, h) => format!("{}, {}", minutos_pt(m), horas_pt(h, None)),
        };
        let mut texto = quando_hora;
        // Mês primeiro; dia do mês e dia da semana juntos no fim, porque o cron os soma (OU)
        if mes != "*" {
            let nomes: Vec<&str> = (1..=12)
                .filter(|i| self.meses[*i])
                .map(|i| MESES_PT[i - 1])
                .collect();
            texto.push_str(&format!(", em {}", juntar(&nomes)));
        }
        let dia = (d != "*").then(|| format!("{} do mês", com_artigo(d, "no dia", "nos dias")));
        let semana = (s != "*").then(|| {
            let dias: Vec<&str> = (0..7)
                .filter(|i| self.semana[*i])
                .map(|i| DIAS_PT[i])
                .collect();
            juntar(&dias)
        });
        match (dia, semana) {
            (Some(dia), Some(semana)) => texto.push_str(&format!(
                ", {dia} ou em qualquer {semana} (basta um dos dois)"
            )),
            (Some(dia), None) => texto.push_str(&format!(", {dia}")),
            (None, Some(semana)) => texto.push_str(&format!(", {semana}")),
            (None, None) => {}
        }
        let mut letras = texto.chars();
        letras.next().map_or(String::new(), |c| {
            c.to_uppercase().collect::<String>() + letras.as_str()
        })
    }
}
// #endregion

// #region Descrição em português
// "a", "a e b", "a, b e c"
fn juntar(itens: &[&str]) -> String {
    match itens.split_last() {
        Some((ultimo, resto)) if !resto.is_empty() => format!("{} e {ultimo}", resto.join(", ")),
        _ => itens.concat(),
    }
}

// Uma parte do campo por extenso: "5" / "de 9 a 17" / "a cada 15" / "de 0 a 30 a cada 5"
fn parte_pt(parte: &str) -> String {
    let (faixa, passo) = match parte.split_once('/') {
        Some((f, p)) => (f, Some(p)),
        None => (parte, None),
    };
    let base = match faixa.split_once('-') {
        Some((a, b)) => format!("de {a} a {b}"),
        None if faixa == "*" => String::new(),
        None => faixa.to_string(),
    };
    match (base.is_empty(), passo) {
        (true, Some(p)) => format!("a cada {p}"),
        (false, Some(p)) => format!("{base}, a cada {p}"),
        _ => base,
    }
}

// Uma lista de partes: "1, 5 e de 10 a 12"
fn lista_pt(campo: &str) -> String {
    let partes: Vec<String> = campo.split(',').map(parte_pt).collect();
    match partes.split_last() {
        Some((ultima, resto)) if !resto.is_empty() => format!("{} e {ultima}", resto.join(", ")),
        _ => partes.concat(),
    }
}

// "no dia 5" / "nos dias 1 e 15" / "nos dias de 1 a 10"
fn com_artigo(campo: &str, um: &str, varios: &str) -> String {
    if campo.parse::<u32>().is_ok() {
        format!("{um} {campo}")
    } else {
        format!("{varios} {}", lista_pt(campo))
    }
}

// O campo minuto por extenso
fn minutos_pt(campo: &str) -> String {
    com_artigo(campo, "no minuto", "nos minutos")
}

// O campo hora por extenso: "das 9h às 17h", "às 8h e 18h", "a cada 2 horas"; com o último
// minuto da faixa, "das 9h às 17h45"
fn horas_pt(campo: &str, ultimo_minuto: Option<u32>) -> String {
    if let Some(p) = campo.strip_prefix("*/") {
        return format!("a cada {p} horas");
    }
    if let Some((a, b)) = campo
        .split_once('-')
        .filter(|_| !campo.contains([',', '/']))
    {
        return match ultimo_minuto {
            Some(min) => format!("das {a}h às {b}h{min:0>2}"),
            None => format!("das {a}h às {b}h"),
        };
    }
    if campo.parse::<u32>().is_ok() {
        return format!("às {campo}h");
    }
    format!("nas horas {}", lista_pt(campo))
}
// #endregion

// #region Próximas execuções
impl Cron {
    // As próximas `quantidade` execuções depois de `desde` (procura até 5 anos à frente)
    pub fn proximas<Tz: TimeZone>(
        &self,
        desde: DateTime<Tz>,
        quantidade: usize,
    ) -> Vec<DateTime<Tz>> {
        let mut lista = Vec::new();
        let mut atual = desde
            .with_second(0)
            .and_then(|t| t.with_nanosecond(0))
            .unwrap_or(desde.clone())
            + Duration::minutes(1);
        let limite = desde + Duration::days(5 * 366);
        while lista.len() < quantidade && atual < limite {
            if !self.dia_vale(&atual) {
                atual = (atual.clone() + Duration::days(1))
                    .with_hour(0)
                    .and_then(|t| t.with_minute(0))
                    .unwrap_or(atual + Duration::days(1));
                continue;
            }
            if self.horas[atual.hour() as usize] && self.minutos[atual.minute() as usize] {
                lista.push(atual.clone());
            }
            atual = atual + Duration::minutes(1);
        }
        lista
    }

    // Mês e dia (dia do mês OU da semana, quando os dois são restritos, como no cron)
    fn dia_vale<Tz: TimeZone>(&self, t: &DateTime<Tz>) -> bool {
        let dia = self.dias[t.day() as usize];
        let semana = self.semana[t.weekday().num_days_from_sunday() as usize];
        let combina = match (self.dia_livre, self.semana_livre) {
            (true, true) => true,
            (true, false) => semana,
            (false, true) => dia,
            (false, false) => dia || semana,
        };
        self.meses[t.month() as usize] && combina
    }
}

// As próximas execuções a partir de agora, no horário local, por extenso
pub fn proximas_locais(cron: &Cron, quantidade: usize) -> String {
    let lista = cron.proximas(Local::now(), quantidade);
    if lista.is_empty() {
        return "Nenhuma execução nos próximos 5 anos.".into();
    }
    lista
        .iter()
        .map(|t| {
            format!(
                "{} ({})\n",
                t.format("%d/%m/%Y %H:%M"),
                DIAS_PT[t.weekday().num_days_from_sunday() as usize]
            )
        })
        .collect()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use chrono::Utc;

    #[test]
    fn le_e_descreve() {
        assert_eq!(
            ler("0 9 * * 1-5").unwrap().descrever(),
            "Às 09:00, segunda, terça, quarta, quinta e sexta"
        );
        assert_eq!(ler("*/5 * * * *").unwrap().descrever(), "A cada 5 minutos");
        assert!(ler("60 * * * *").is_err());
        assert!(ler("* * *").is_err());
        assert!(ler("* * * JAN-MAR MON").is_ok());
        for (_, expressao) in ATALHOS {
            assert!(ler(expressao).is_ok(), "{expressao}");
        }
    }

    #[test]
    fn calcula_as_proximas() {
        let inicio = Utc.with_ymd_and_hms(2026, 12, 17, 10, 7, 30).unwrap();
        let p = ler("*/15 * * * *").unwrap().proximas(inicio, 3);
        assert_eq!(
            p.iter()
                .map(|t| t.format("%H:%M").to_string())
                .collect::<Vec<_>>(),
            ["10:15", "10:30", "10:45"]
        );
        let natal = ler("0 0 25 12 *").unwrap().proximas(inicio, 2);
        assert_eq!(natal[1].format("%Y-%m-%d").to_string(), "2027-12-25");
        let bissexto = ler("0 0 29 2 *").unwrap().proximas(inicio, 1);
        assert_eq!(bissexto[0].format("%Y-%m-%d").to_string(), "2028-02-29");
    }

    #[test]
    fn atalhos_e_mensagens() {
        assert_eq!(ler("@daily").unwrap(), ler("0 0 * * *").unwrap());
        assert_eq!(ler("@HOURLY").unwrap(), ler("0 * * * *").unwrap());
        assert_eq!(ler("@reboot").unwrap_err(), REBOOT);
        assert!(
            ler("5-1 * * * *")
                .unwrap_err()
                .contains("Faixa invertida no minuto")
        );
        assert!(ler("a b c d e").unwrap_err().contains("no minuto"));
        assert!(
            ler("0 0 * JAN,DEC *")
                .unwrap()
                .descrever()
                .contains("janeiro e dezembro")
        );
    }

    #[test]
    fn descricao_sem_sintaxe_crua() {
        let d = ler("*/15 9-17 * * 1-5").unwrap().descrever();
        assert!(d.starts_with("A cada 15 minutos, das 9h às 17h45"), "{d}");
        let d = ler("0,30 8,18 1,15 * *").unwrap().descrever();
        assert!(
            d.starts_with("Nos minutos 0 e 30, nas horas 8 e 18") && d.contains("nos dias 1 e 15"),
            "{d}"
        );
        assert!(!d.contains('*'), "{d}");
    }

    #[test]
    fn dia_e_semana_juntos_ficam_claros() {
        let d = ler("0 0 1 jan-mar mon").unwrap().descrever();
        assert_eq!(
            d,
            "Às 00:00, em janeiro, fevereiro e março, no dia 1 do mês ou em qualquer segunda (basta um dos dois)"
        );
    }
}
// #endregion

// O caso do QA de 2026-12-17: a conta é instantânea (o travamento era da fila do Aylis)
#[cfg(test)]
mod reproducao_qa {
    use super::*;

    #[test]
    fn expressao_do_qa_termina_rapido() {
        let inicio = std::time::Instant::now();
        let lida = ler("*/15 9-17 * * 1-5").unwrap();
        let texto = proximas_locais(&lida, 10);
        assert_eq!(texto.lines().count(), 10, "{texto}");
        assert!(inicio.elapsed().as_millis() < 500, "{:?}", inicio.elapsed());
    }
}
