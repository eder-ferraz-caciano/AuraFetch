//! Senhas e tokens das requisições e pastas (bearer, basic, API key, client secret e
//! access_token do OAuth 2) ficam no chaveiro do sistema, não no `workspace.json`. No
//! arquivo fica só a marca [`MARCA`]; ao carregar, a marca volta a ser o valor do chaveiro.
//! O export sai sem eles, salvo quando o usuário pede para incluir.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use super::modelo::{Auth, Banco, No, Variavel};

// #region Tipos
/// O que fica no arquivo no lugar do segredo.
pub const MARCA: &str = "🔒 no chaveiro do sistema";

/// Onde os segredos moram (o chaveiro do sistema no app; a memória nos testes).
pub trait Cofre: Send + Sync {
    fn guardar(&self, chave: &str, valor: &str) -> Result<(), String>;
    fn ler(&self, chave: &str) -> Result<Option<String>, String>;
    fn esquecer(&self, chave: &str) -> Result<(), String>;
}

/// O chaveiro do sistema (Secret Service / KWallet; no Windows, o Gerenciador de
/// Credenciais, dentro de [`EmPartes`]), serviço "AuraFetch HTTP".
pub struct Chaveiro(pub &'static str);

/// Um cofre em memória (testes e app de teste: nunca toca no chaveiro do usuário).
#[derive(Default)]
pub struct Memoria(Mutex<HashMap<String, String>>);

/// Divide valores grandes: uma credencial do Windows guarda até 2.560 bytes (1.280 unidades
/// UTF-16), e um JWT passa disso. A entrada principal vira um índice para as partes.
pub struct EmPartes<C>(pub C);

/// O maior valor numa entrada só, em unidades UTF-16 (folga para o limite do Windows).
const MAX_PARTE: usize = 1200;
/// O começo do índice (caractere de controle: não aparece num segredo digitado).
const INDICE: &str = "\u{1}partes:";

static COFRE: OnceLock<Box<dyn Cofre>> = OnceLock::new();
/// O que já foi guardado neste processo (só fala com o chaveiro quando muda).
static GRAVADOS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
const SERVICO: &str = "AuraFetch HTTP";
// #endregion

// #region Cofres
impl Cofre for Chaveiro {
    // Guarda no chaveiro do sistema
    fn guardar(&self, chave: &str, valor: &str) -> Result<(), String> {
        keyring::Entry::new(self.0, chave)
            .and_then(|e| e.set_password(valor))
            .map_err(|e| e.to_string())
    }

    // Lê do chaveiro do sistema
    fn ler(&self, chave: &str) -> Result<Option<String>, String> {
        match keyring::Entry::new(self.0, chave).and_then(|e| e.get_password()) {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    // Apaga do chaveiro do sistema
    fn esquecer(&self, chave: &str) -> Result<(), String> {
        match keyring::Entry::new(self.0, chave).and_then(|e| e.delete_credential()) {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

impl Cofre for Memoria {
    // Guarda na memória
    fn guardar(&self, chave: &str, valor: &str) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|e| e.to_string())?
            .insert(chave.into(), valor.into());
        Ok(())
    }

    // Lê da memória
    fn ler(&self, chave: &str) -> Result<Option<String>, String> {
        Ok(self
            .0
            .lock()
            .map_err(|e| e.to_string())?
            .get(chave)
            .cloned())
    }

    // Apaga da memória
    fn esquecer(&self, chave: &str) -> Result<(), String> {
        self.0.lock().map_err(|e| e.to_string())?.remove(chave);
        Ok(())
    }
}

/// O chaveiro do sistema para um serviço (no Windows, com os segredos grandes em partes).
pub fn chaveiro(servico: &'static str) -> Box<dyn Cofre> {
    if cfg!(windows) {
        Box::new(EmPartes(Chaveiro(servico)))
    } else {
        Box::new(Chaveiro(servico))
    }
}

// Corta o texto em partes de até `max` unidades UTF-16, sem partir um caractere
fn cortar_partes(valor: &str, max: usize) -> Vec<String> {
    let mut partes = vec![String::new()];
    let mut usado = 0;
    for c in valor.chars() {
        if usado + c.len_utf16() > max {
            partes.push(String::new());
            usado = 0;
        }
        usado += c.len_utf16();
        if let Some(p) = partes.last_mut() {
            p.push(c);
        }
    }
    partes
}

impl<C: Cofre> EmPartes<C> {
    // O índice guardado: a geração (a ou b) e quantas partes
    fn indice(&self, chave: &str) -> Result<Option<(char, usize)>, String> {
        Ok(self.0.ler(chave)?.as_deref().and_then(ler_indice))
    }

    // Apaga as partes de uma geração (todas, mesmo se uma falhar; devolve a primeira falha)
    fn apagar_partes(&self, chave: &str, (geracao, n): (char, usize)) -> Result<(), String> {
        (0..n)
            .map(|i| self.0.esquecer(&format!("{chave}#{geracao}{i}")))
            .fold(Ok(()), |antes, r| antes.and(r))
    }
}

// Lê o índice das partes ("a3": geração a, três partes)
fn ler_indice(texto: &str) -> Option<(char, usize)> {
    let resto = texto.strip_prefix(INDICE)?;
    let geracao = resto.chars().next().filter(|g| matches!(g, 'a' | 'b'))?;
    Some((geracao, resto[1..].parse().ok()?))
}

impl<C: Cofre> Cofre for EmPartes<C> {
    // Grava as partes novas antes do índice: se parar no meio, o valor antigo continua inteiro
    fn guardar(&self, chave: &str, valor: &str) -> Result<(), String> {
        let antes = self.indice(chave)?;
        if valor.encode_utf16().count() <= MAX_PARTE && !valor.starts_with(INDICE) {
            self.0.guardar(chave, valor)?;
        } else {
            let geracao = if antes.is_some_and(|(g, _)| g == 'a') { 'b' } else { 'a' };
            let partes = cortar_partes(valor, MAX_PARTE);
            for (i, p) in partes.iter().enumerate() {
                self.0.guardar(&format!("{chave}#{geracao}{i}"), p)?;
            }
            self.0.guardar(chave, &format!("{INDICE}{geracao}{}", partes.len()))?;
        }
        // O valor novo já vale: sobra de parte antiga não é erro
        if let Some(a) = antes {
            let _ = self.apagar_partes(chave, a);
        }
        Ok(())
    }

    // Junta as partes; faltando uma, é erro (nunca um segredo pela metade)
    fn ler(&self, chave: &str) -> Result<Option<String>, String> {
        let Some(texto) = self.0.ler(chave)? else { return Ok(None) };
        let Some((geracao, n)) = ler_indice(&texto) else { return Ok(Some(texto)) };
        let mut inteiro = String::new();
        for i in 0..n {
            inteiro += &self
                .0
                .ler(&format!("{chave}#{geracao}{i}"))?
                .ok_or("o segredo está incompleto no chaveiro: digite de novo")?;
        }
        Ok(Some(inteiro))
    }

    // Apaga as partes e a entrada principal
    fn esquecer(&self, chave: &str) -> Result<(), String> {
        if let Some(i) = self.indice(chave)? {
            self.apagar_partes(chave, i)?;
        }
        self.0.esquecer(chave)
    }
}

// Troca o cofre deste processo (o app de teste usa a memória); vale só antes do primeiro uso
pub fn usar_cofre(cofre: Box<dyn Cofre>) {
    let _ = COFRE.set(cofre);
}

// O cofre em uso (o chaveiro do sistema, se ninguém trocou)
fn cofre() -> &'static dyn Cofre {
    // Nos testes da biblioteca, nunca o chaveiro do usuário
    COFRE
        .get_or_init(|| {
            if cfg!(test) {
                Box::new(Memoria::default())
            } else {
                chaveiro(SERVICO)
            }
        })
        .as_ref()
}
// #endregion

// #region Separar e juntar
// Os campos secretos de uma auth, com o nome de cada um
fn campos(auth: &mut Auth) -> Vec<(&'static str, &mut String)> {
    let mut lista: Vec<(&'static str, &mut String)> = Vec::new();
    if let Some(v) = auth.token.as_mut() {
        lista.push(("token", v));
    }
    if let Some(v) = auth.password.as_mut() {
        lista.push(("password", v));
    }
    if let Some(v) = auth.api_key_value.as_mut() {
        lista.push(("apiKeyValue", v));
    }
    if let Some(o) = auth.oauth2_config.as_mut() {
        lista.push(("clientSecret", &mut o.client_secret));
        lista.push(("accessToken", &mut o.access_token));
    }
    lista
}

// Tira os segredos que o tipo da auth não usa (o token de um Bearer que virou "Nenhuma" não
// fica gravado nem conta para o export)
fn sem_campos_de_outro_tipo(auth: &mut Auth) {
    let tipo = auth.tipo.as_str();
    if tipo != "bearer" {
        auth.token = None;
    }
    if tipo != "basic" {
        auth.password = None;
    }
    if tipo != "apikey" {
        auth.api_key_value = None;
    }
    if tipo != "oauth2"
        && let Some(o) = auth.oauth2_config.as_mut()
    {
        o.client_secret.clear();
        o.access_token.clear();
    }
}

// Um valor que é só uma variável ({{token}}) não é segredo: fica no arquivo
fn so_variavel(valor: &str) -> bool {
    let v = valor.trim();
    v.starts_with("{{") && v.ends_with("}}") && v.matches("{{").count() == 1
}

// Visita cada auth da árvore com a chave dela (id do nó + de onde veio)
fn cada_auth(nos: &mut [No], f: &mut dyn FnMut(String, &mut Auth)) {
    for no in nos {
        if let Some(r) = no.request.as_mut() {
            f(format!("{}.request", no.id), &mut r.auth);
        }
        if let Some(c) = no.folder_config.as_mut() {
            f(format!("{}.folder", no.id), &mut c.auth);
        }
        if let Some(filhos) = no.children.as_mut() {
            cada_auth(filhos, f);
        }
    }
}

// Visita cada variável secreta (globais, pastas e ambientes) com a chave dela no cofre
fn cada_variavel_secreta(banco: &mut Banco, f: &mut dyn FnMut(String, &mut Variavel)) {
    for v in banco.globals.iter_mut().filter(|v| v.secret) {
        f(format!("globais.{}.var", v.id), v);
    }
    fn nos(lista: &mut [No], f: &mut dyn FnMut(String, &mut Variavel)) {
        for no in lista {
            if let Some(vars) = no.folder_config.as_mut().and_then(|c| c.variables.as_mut()) {
                for v in vars.iter_mut().filter(|v| v.secret) {
                    f(format!("{}.pasta.{}.var", no.id, v.id), v);
                }
            }
            if let Some(c) = no.workspace_config.as_mut() {
                for a in c.environments.iter_mut() {
                    for v in a.variables.iter_mut().filter(|v| v.secret) {
                        f(format!("{}.amb.{}.{}.var", no.id, a.id, v.id), v);
                    }
                }
            }
            if let Some(filhos) = no.children.as_mut() {
                nos(filhos, f);
            }
        }
    }
    nos(&mut banco.collection, f);
}

// Cada valor secreto da coleção (auths e variáveis secretas), com a chave no cofre
fn cada_segredo(banco: &mut Banco, f: &mut dyn FnMut(String, &mut String)) {
    cada_auth(&mut banco.collection, &mut |base, auth| {
        sem_campos_de_outro_tipo(auth);
        for (nome, valor) in campos(auth) {
            f(format!("{base}.{nome}"), valor);
        }
    });
    cada_variavel_secreta(banco, &mut |chave, v| f(chave, &mut v.value));
}

// A cópia para gravar: segredos no cofre e a marca no lugar. Se o cofre falhar, o segredo
// fica no arquivo (não se perde) e o aviso volta para a tela
pub fn para_gravar(banco: &Banco) -> (Banco, Option<String>) {
    let mut copia = banco.clone();
    let mut aviso = None;
    let mut vistos: HashMap<String, String> = HashMap::new();
    let mut gravados = GRAVADOS.lock().unwrap_or_else(|e| e.into_inner());
    let anteriores = gravados.get_or_insert_with(HashMap::new);
    cada_segredo(&mut copia, &mut |chave, valor| {
        if valor.is_empty() || valor == MARCA || so_variavel(valor) {
            return;
        }
        let mudou = anteriores.get(&chave) != Some(valor);
        if mudou && let Err(e) = cofre().guardar(&chave, valor) {
            aviso.get_or_insert(format!(
                "O chaveiro do sistema não aceitou os segredos ({e}); eles ficaram no arquivo da coleção (só seu, 0600)."
            ));
            return;
        }
        vistos.insert(chave, valor.clone());
        *valor = MARCA.into();
    });
    // O que saiu da coleção sai do cofre também
    for chave in anteriores.keys().filter(|c| !vistos.contains_key(*c)) {
        let _ = cofre().esquecer(chave);
    }
    *anteriores = vistos;
    (copia, aviso)
}

// Depois de carregar: troca cada marca pelo valor do cofre (sem ele, o campo fica vazio e
// o aviso diz quantos faltaram)
pub fn ao_carregar(banco: &mut Banco) -> Option<String> {
    let mut faltaram = 0;
    let mut gravados = GRAVADOS.lock().unwrap_or_else(|e| e.into_inner());
    let anteriores = gravados.get_or_insert_with(HashMap::new);
    cada_segredo(banco, &mut |chave, valor| {
        if valor != MARCA {
            return;
        }
        match cofre().ler(&chave) {
            Ok(Some(v)) => {
                anteriores.insert(chave, v.clone());
                *valor = v;
            }
            _ => {
                faltaram += 1;
                valor.clear();
            }
        }
    });
    (faltaram > 0).then(|| {
        format!("{faltaram} senha(s)/token(s) não estão no chaveiro do sistema; preencha de novo.")
    })
}

// Quantos segredos a coleção tem (para dizer o que o export deixou de fora)
pub fn contar(banco: &Banco) -> usize {
    let mut copia = banco.clone();
    let mut n = 0;
    cada_segredo(&mut copia, &mut |_, valor| {
        if !valor.is_empty() && !so_variavel(valor) {
            n += 1;
        }
    });
    n
}

// A cópia para exportar sem segredos (os campos ficam vazios)
pub fn sem_segredos(banco: &Banco) -> Banco {
    let mut copia = banco.clone();
    cada_segredo(&mut copia, &mut |_, valor| {
        if !so_variavel(valor) {
            valor.clear();
        }
    });
    copia
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    // Um JWT grande vai e volta inteiro, em entradas que cabem no Windows, sem deixar sobra
    #[test]
    fn segredo_grande_em_partes() {
        let c = EmPartes(Memoria::default());
        let grande = "aé🔒".repeat(1500);
        c.guardar("k", &grande).unwrap();
        assert_eq!(c.ler("k").unwrap().as_deref(), Some(grande.as_str()));
        assert!(c.0.0.lock().unwrap().values().all(|v| v.encode_utf16().count() <= 1280));
        let outro = "x".repeat(3000);
        c.guardar("k", &outro).unwrap();
        assert_eq!(c.ler("k").unwrap().as_deref(), Some(outro.as_str()));
        assert_eq!(c.0.0.lock().unwrap().len(), 4, "índice e três partes");
        c.0.esquecer("k#b1").unwrap();
        assert!(c.ler("k").is_err(), "nunca pela metade");
        c.guardar("k", "curto").unwrap();
        assert_eq!(c.ler("k").unwrap().as_deref(), Some("curto"));
        assert_eq!(c.0.0.lock().unwrap().len(), 1);
        c.guardar("k", &grande).unwrap();
        c.esquecer("k").unwrap();
        assert!(c.0.0.lock().unwrap().is_empty());
    }

    // O Gerenciador de Credenciais de verdade (chave só deste teste, apagada no fim)
    #[cfg(windows)]
    #[test]
    fn chaveiro_do_windows_guarda_de_verdade() {
        let c = EmPartes(Chaveiro(SERVICO));
        let chave = format!("teste-{}", std::process::id());
        let grande = "token.".repeat(1000);
        c.guardar(&chave, &grande).unwrap();
        let lido = c.ler(&chave);
        c.esquecer(&chave).unwrap();
        assert_eq!(lido.unwrap().as_deref(), Some(grande.as_str()));
        assert_eq!(c.ler(&chave).unwrap(), None);
    }

    /// Os testes dividem o cofre e o "já gravado": um por vez (gravar apaga o que não está na
    /// coleção dele, e outro teste em paralelo perderia as chaves).
    static TRAVA: Mutex<()> = Mutex::new(());
    use crate::modulos::http::modelo::{OAuth2, Requisicao};

    // Um banco com uma requisição bearer e uma pasta com OAuth 2
    fn banco() -> Banco {
        let mut r = Requisicao::default();
        r.auth = Auth {
            tipo: "bearer".into(),
            token: Some("tok-secreto".into()),
            ..Auth::default()
        };
        let pasta = No {
            id: "p1".into(),
            tipo: "folder".into(),
            folder_config: Some(crate::modulos::http::modelo::ConfigPasta {
                auth: Auth {
                    tipo: "oauth2".into(),
                    oauth2_config: Some(OAuth2 {
                        client_secret: "cs-secreto".into(),
                        access_token: "at-secreto".into(),
                        ..OAuth2::default()
                    }),
                    ..Auth::default()
                },
                ..Default::default()
            }),
            children: Some(vec![No {
                id: "r1".into(),
                tipo: "request".into(),
                request: Some(r),
                ..No::default()
            }]),
            ..No::default()
        };
        Banco {
            collection: vec![pasta],
            globals: Vec::new(),
        }
    }

    // O arquivo gravado não tem nenhum segredo, e carregar traz todos de volta
    #[test]
    fn segredos_saem_do_arquivo_e_voltam_ao_carregar() {
        let _vez = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
        usar_cofre(Box::new(Memoria::default()));
        let original = banco();
        let (gravado, aviso) = para_gravar(&original);
        assert!(aviso.is_none());
        let json = serde_json::to_string(&gravado).unwrap();
        for s in ["tok-secreto", "cs-secreto", "at-secreto"] {
            assert!(!json.contains(s), "{s} ficou no arquivo");
        }
        assert!(json.contains(MARCA));
        let mut lido: Banco = serde_json::from_str(&json).unwrap();
        assert!(ao_carregar(&mut lido).is_none());
        assert_eq!(lido, original);
    }

    // O export sem segredos não leva nenhum; uma variável ({{token}}) continua
    #[test]
    fn export_sem_segredos() {
        let _vez = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
        let mut b = banco();
        if let Some(r) = b.collection[0].children.as_mut().unwrap()[0]
            .request
            .as_mut()
        {
            r.auth.token = Some("{{token}}".into());
        }
        let json = serde_json::to_string(&sem_segredos(&b)).unwrap();
        assert!(!json.contains("cs-secreto") && !json.contains("at-secreto"));
        assert!(json.contains("{{token}}"));
    }

    // Sem o segredo no cofre, o campo vem vazio e o aviso conta quantos faltaram
    #[test]
    fn marca_sem_cofre_vira_vazio_com_aviso() {
        let _vez = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
        usar_cofre(Box::new(Memoria::default()));
        let mut b = banco();
        if let Some(r) = b.collection[0].children.as_mut().unwrap()[0]
            .request
            .as_mut()
        {
            r.auth.token = Some(MARCA.into());
        }
        b.collection[0].id = "outro-id-sem-cofre".into();
        b.collection[0].children.as_mut().unwrap()[0].id = "r-sem-cofre".into();
        if let Some(c) = b.collection[0].folder_config.as_mut() {
            c.auth.oauth2_config = None;
        }
        let aviso = ao_carregar(&mut b).unwrap();
        assert!(aviso.starts_with("1 senha"), "{aviso}");
        let r = b.collection[0].children.as_ref().unwrap()[0]
            .request
            .as_ref()
            .unwrap();
        assert_eq!(r.auth.token.as_deref(), Some(""));
    }
    // N4: Bearer que virou "Nenhuma" não grava a marca nem conta como segredo do export
    #[test]
    fn auth_nenhuma_nao_grava_token_antigo() {
        let _vez = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
        usar_cofre(Box::new(Memoria::default()));
        let mut b = banco();
        let pasta = &mut b.collection[0];
        pasta.folder_config.as_mut().unwrap().auth.tipo = "none".into();
        let r = pasta.children.as_mut().unwrap()[0]
            .request
            .as_mut()
            .unwrap();
        r.auth.tipo = "none".into();
        let (gravado, _) = para_gravar(&b);
        let json = serde_json::to_string(&gravado).unwrap();
        assert!(!json.contains(MARCA), "{json}");
        assert!(!json.contains("tok-secreto") && !json.contains("cs-secreto"));
        assert_eq!(contar(&b), 0);
        // O mesmo token com o tipo Bearer continua sendo segredo
        assert_eq!(contar(&banco()), 3);
    }

    // Variável secreta de ambiente: o valor vai ao cofre, volta ao carregar e sai do export
    #[test]
    fn variavel_secreta_no_chaveiro() {
        let _vez = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
        usar_cofre(Box::new(Memoria::default()));
        let mut b = banco();
        let mut w = crate::modulos::http::modelo::novo_workspace("W");
        w.id = "w-secreta".into();
        let amb = &mut w.workspace_config.as_mut().unwrap().environments[0];
        amb.variables.push(Variavel { description: None,
            id: "v-senha".into(),
            key: "senha".into(),
            value: "s3gr3do-do-dev".into(),
            secret: true,
        });
        b.collection.push(w);
        b.globals.push(Variavel { description: None,
            id: "g-publica".into(),
            key: "base".into(),
            value: "http://h".into(),
            secret: false,
        });
        let (gravado, aviso) = para_gravar(&b);
        assert!(aviso.is_none());
        let json = serde_json::to_string(&gravado).unwrap();
        assert!(!json.contains("s3gr3do-do-dev"), "a senha ficou no arquivo");
        assert!(json.contains("\"secret\":true") && json.contains("http://h"));
        let mut lido: Banco = serde_json::from_str(&json).unwrap();
        assert!(ao_carregar(&mut lido).is_none());
        assert_eq!(lido, b);
        let export = serde_json::to_string(&sem_segredos(&b)).unwrap();
        assert!(!export.contains("s3gr3do-do-dev") && export.contains("http://h"));
        assert_eq!(contar(&b), contar(&banco()) + 1);
    }
}
