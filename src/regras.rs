//! Regras do app, sem nada de tela.

use crate::produtos::{GERAIS, OUTROS, PRODUTOS, Produto, menus};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

const MAX_NOME: usize = 60;
pub const MAX_QTD: u32 = 999;
const TITULO_DO_ARQUIVO: &str = "TEM EM CASA";

/// Um produto na lista de compras. Os comprados ficam na ordem em que foram marcados.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub nome: String,
    pub secao: &'static str,
    pub qtd: u32,
    pub comprado: bool,
}

pub fn normalizar(s: &str) -> String {
    s.trim()
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

fn singular(palavra: &str) -> String {
    const FINAIS: &[(&str, &str)] = &[
        ("oes", "ao"), ("aes", "ao"), ("aos", "ao"), ("ais", "al"), ("eis", "el"), ("res", "r"), ("ns", "m"), ("s", ""),
    ];
    for (plural, um) in FINAIS {
        if let Some(raiz) = palavra.strip_suffix(plural) {
            return format!("{raiz}{um}");
        }
    }
    palavra.to_string()
}

/// Identidade do produto: nomes que só diferem em acento, maiúscula, plural, hífen ou barra são o mesmo.
pub fn chave(nome: &str) -> String {
    let nome = normalizar(nome);
    let palavras = nome.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty());
    palavras.map(singular).collect::<Vec<_>>().join(" ")
}

/// Tira espaços repetidos e o "|" que separa os campos no arquivo, e limita o tamanho.
pub fn limpar_nome(nome: &str) -> String {
    let nome = nome.replace('|', " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let nome: String = nome.chars().take(MAX_NOME).collect();
    let mut letras = nome.trim().chars();
    letras.next().map(|c| c.to_uppercase().chain(letras).collect()).unwrap_or_default()
}

// ---------- Nomes que o app conhece ----------

struct Vocabulario {
    /// Nomes e apelidos dos produtos do arquivo.
    exatos: HashMap<String, &'static Produto>,
    /// Começos de nome ("queijo", "pão de") e o menu com mais produtos que começam assim.
    comecos: HashMap<String, &'static str>,
}

static VOCABULARIO: LazyLock<Vocabulario> = LazyLock::new(|| {
    let mut exatos = HashMap::new();
    for nomes in [|p: &Produto| vec![p.nome], |p: &Produto| p.apelidos.clone(), |p: &Produto| vec![p.nome_falado()]] {
        for p in PRODUTOS.iter() {
            for nome in nomes(p) {
                exatos.entry(chave(nome)).or_insert(p);
            }
        }
    }
    let mut contagem: HashMap<String, Vec<(&'static str, u32)>> = HashMap::new();
    for p in PRODUTOS.iter() {
        let k = chave(p.nome_falado());
        for fim in k.match_indices(' ').map(|(i, _)| i).chain([k.len()]) {
            let votos = contagem.entry(k[..fim].to_string()).or_default();
            match votos.iter_mut().find(|(m, _)| *m == p.menu) {
                Some((_, n)) => *n += 1,
                None => votos.push((p.menu, 1)),
            }
        }
    }
    // No empate, vale o menu que vem antes no arquivo.
    let mais_votado = |votos: Vec<(&'static str, u32)>| votos.into_iter().rev().max_by_key(|(_, n)| *n).map_or(OUTROS, |v| v.0);
    let mut comecos: HashMap<_, _> = contagem.into_iter().map(|(k, votos)| (k, mais_votado(votos))).collect();
    for (menu, nomes) in GERAIS {
        comecos.extend(nomes.split('/').map(|n| (chave(n), *menu)));
    }
    Vocabulario { exatos, comecos }
});

/// Nome e seção do que foi escrito ou falado. "Arroz" continua "Arroz", na seção dos produtos que começam assim.
pub fn reconhecer(nome: &str, itens: &[Item]) -> (String, &'static str) {
    if let Some(i) = posicao(itens, nome) {
        return (itens[i].nome.clone(), itens[i].secao);
    }
    let k = chave(nome);
    if let Some(p) = VOCABULARIO.exatos.get(&k) {
        return (p.nome.to_string(), p.menu);
    }
    let secao = |comeco| {
        let produto = VOCABULARIO.exatos.get(comeco).map(|p| p.menu);
        produto.or_else(|| VOCABULARIO.comecos.get(comeco).copied())
    };
    let mut fins = k.match_indices(' ').map(|(i, _)| i).chain([k.len()]).rev();
    (limpar_nome(nome), fins.find_map(|fim| secao(&k[..fim])).unwrap_or(OUTROS))
}

// ---------- Lista de compras ----------

pub fn posicao(itens: &[Item], nome: &str) -> Option<usize> {
    let k = chave(nome);
    itens.iter().position(|i| chave(&i.nome) == k)
}

/// Põe no fim da lista, no lugar do mesmo produto se ele já estava lá.
pub fn por_na_lista(itens: &mut Vec<Item>, item: Item) {
    if let Some(i) = posicao(itens, &item.nome) {
        itens.remove(i);
    }
    itens.push(item);
}

pub fn alternar_comprado(itens: &mut Vec<Item>, nome: &str) {
    if let Some(i) = posicao(itens, nome) {
        let item = itens.remove(i);
        itens.push(Item { comprado: !item.comprado, ..item });
    }
}

/// O que falta comprar, na ordem dos menus. Seção sem item não aparece.
pub fn por_secao(itens: &[Item]) -> Vec<(&'static str, Vec<&Item>)> {
    let secao = |nome| {
        let mut grupo: Vec<_> = itens.iter().filter(|i| i.secao == nome && !i.comprado).collect();
        grupo.sort_by_key(|i| normalizar(&i.nome));
        (nome, grupo)
    };
    menus().chain([OUTROS]).map(secao).filter(|(_, grupo)| !grupo.is_empty()).collect()
}

pub fn texto_da_lista(itens: &[Item]) -> String {
    let mut texto = "*Lista de compras*".to_string();
    for (secao, grupo) in por_secao(itens) {
        texto += &format!("\n\n*{secao}*");
        for i in grupo {
            texto += &format!("\n- {} x {}", i.qtd, i.nome);
        }
    }
    texto
}

/// Junta o que foi dito com o que já está na lista. Sem quantidade, vale a da lista ou 1.
fn montar_item(nome: &str, qtd: Option<u32>, comprado: bool, itens: &[Item]) -> Item {
    let (mut nome, mut secao) = reconhecer(nome, itens);
    let mut na_lista = posicao(itens, &nome);
    if comprado && na_lista.is_none() {
        // "Comprei leite" vale para o "Leite Integral" que está na lista.
        let comeco = chave(&nome) + " ";
        na_lista = itens.iter().position(|i| !i.comprado && chave(&i.nome).starts_with(&comeco));
    }
    let antes = na_lista.map(|i| &itens[i]);
    if let Some(i) = antes {
        (nome, secao) = (i.nome.clone(), i.secao);
    }
    let qtd = qtd.or(antes.filter(|i| !i.comprado).map(|i| i.qtd)).unwrap_or(1);
    Item { nome, secao, qtd, comprado }
}

/// "2 velas" no campo "Outro item" vira 2 x Vela. Devolve None se não há nome.
pub fn item_escrito(texto: &str, itens: &[Item]) -> Option<Item> {
    let palavras: Vec<&str> = texto.split_whitespace().flat_map(separar_unidade).collect();
    // Só algarismos: um nome pode começar com "Dois".
    let tem_numero = palavras.first()?.starts_with(|c: char| c.is_ascii_digit());
    let norm: Vec<String> = palavras.iter().map(|p| normalizar(p)).collect();
    let da_lista: HashSet<String> = itens.iter().map(|i| chave(&i.nome)).collect();
    let conhecido = |i: usize| {
        let raiz: Vec<String> = chave(&palavras[i..].join(" ")).split(' ').map(String::from).collect();
        nome_no_comeco(&raiz, &da_lista) > 0
    };
    let (qtd, usadas) = if tem_numero { quantidade(&norm, norm.len(), conhecido) } else { (None, 0) };
    let nome = palavras[usadas..].join(" ");
    (!chave(&nome).is_empty()).then(|| montar_item(&nome, qtd, false, itens))
}

// ---------- Arquivo gravado ----------

pub fn gerar_arquivo(itens: &[Item]) -> String {
    let mut texto = format!("{TITULO_DO_ARQUIVO} | 2");
    for i in itens {
        texto += &format!("\n{} | {} | {}", i.qtd, if i.comprado { "Comprado" } else { "Comprar" }, i.nome);
    }
    texto
}

/// Lê a lista gravada. Do arquivo das versões até a 0.2.3, vem só o que estava para comprar.
/// Devolve None se o texto não for deste app.
pub fn ler_arquivo(texto: &str) -> Option<Vec<Item>> {
    let mut linhas = texto.lines();
    let versao = linhas.next()?.strip_prefix(TITULO_DO_ARQUIVO)?.split('|').nth(1)?.trim();
    if !["1", "2"].contains(&versao) {
        return None;
    }
    let mut itens = vec![];
    for linha in linhas {
        let campos: Vec<&str> = linha.split('|').map(str::trim).collect();
        let (qtd, comprado, nome) = match (versao, &campos[..]) {
            ("2", [qtd, estado @ ("Comprar" | "Comprado"), nome]) => (qtd.parse().unwrap_or(1), *estado == "Comprado", nome),
            ("1", [nome, _, "Acabando" | "Acabou", ..]) => (1, false, nome),
            _ => continue,
        };
        let (nome, secao) = reconhecer(nome, &[]);
        if !chave(&nome).is_empty() && posicao(&itens, &nome).is_none() {
            itens.push(Item { nome, secao, qtd: qtd.clamp(1, MAX_QTD), comprado });
        }
    }
    Some(itens)
}

// ---------- Frase falada ou escrita ----------

const COMPRAR: &[&str] = &[
    "acabou", "acabaram", "terminou", "terminaram", "nao tem", "nao tem mais", "nao tenho", "nao tenho mais", "falta",
    "faltam", "faltou", "faltando", "esta faltando", "ta faltando", "estou sem", "to sem", "fiquei sem", "preciso",
    "preciso de", "preciso comprar", "precisa", "precisa de", "precisa comprar", "comprar", "compra", "compre", "quero",
    "quero comprar", "tem que comprar", "tenho que comprar", "nao comprei", "acabando", "esta acabando", "ta acabando",
    "estao acabando", "tao acabando", "quase acabando", "esta quase acabando", "ta quase acabando", "no fim",
    "esta no fim", "ta no fim", "pouco", "pouca", "poucos", "poucas", "tem pouco", "tem pouca", "tem poucos",
    "tem poucas", "esta pouco", "ta pouco", "precisar", "precisar de", "precisando", "precisando de", "precisamos",
    "precisamos de", "anota", "anote", "anotar", "bota", "bote", "botar", "coloca", "coloque", "colocar", "poe", "ponha",
    "adiciona", "adicione", "adicionar", "inclui", "inclua", "incluir", "pega", "pegue", "pegar", "traz", "traga", "trazer",
];
const COMPRADO: &[&str] = &[
    "tem", "tenho", "ainda tem", "ainda tenho", "comprei", "compramos", "peguei", "pegamos", "chegou", "chegaram",
    "trouxe", "acabei de comprar", "acabou de chegar", "nao acabou", "nao acabaram", "nao esta acabando",
    "nao ta acabando",
];
const SOBRAS: &[&str] = &[
    "la em casa", "aqui em casa", "em casa", "na lista", "acho", "que", "eu", "ja", "tambem", "aqui", "hoje", "mais",
    "so", "la", "e meio de", "e meia de", "ai", "tudo", "vou", "vamos", "estou", "to", "por favor", "para mim", "pra mim",
    "na lista de compras", "na minha lista",
];
const SEPARADORES: &[&str] = &[",", ".", ";", "e", "mas"];
const ARTIGOS: &[&str] = &["o", "a", "os", "as", "um", "uma"];
const NUMEROS: &[(&str, f32)] = &[
    ("meio", 0.5), ("meia", 0.5), ("dois", 2.), ("duas", 2.), ("tres", 3.), ("quatro", 4.), ("cinco", 5.), ("seis", 6.),
    ("sete", 7.), ("oito", 8.), ("nove", 9.), ("dez", 10.), ("onze", 11.), ("doze", 12.), ("treze", 13.), ("quatorze", 14.),
    ("catorze", 14.), ("quinze", 15.), ("dezesseis", 16.), ("dezessete", 17.), ("dezoito", 18.), ("dezenove", 19.),
    ("vinte", 20.), ("trinta", 30.), ("quarenta", 40.), ("cinquenta", 50.), ("sessenta", 60.), ("setenta", 70.),
    ("oitenta", 80.), ("noventa", 90.), ("cem", 100.), ("cento", 100.), ("duzentos", 200.), ("duzentas", 200.),
    ("trezentos", 300.), ("trezentas", 300.), ("quatrocentos", 400.), ("quatrocentas", 400.), ("quinhentos", 500.),
    ("quinhentas", 500.),
];
const MUITO: &[&str] = &["muito", "muita", "muitos", "muitas", "bastante"];
const MEDIDAS: &[&str] = &["quilo", "kilo", "kg", "grama", "g", "litro", "l", "ml", "duzia", "unidade"];
/// Só contam como medida antes de um produto conhecido: "pé de alface" é alface, mas "pé de moleque" é o nome todo.
const EMBALAGENS: &[&str] = &[
    "pacote", "pacotinho", "caixa", "caixinha", "lata", "latinha", "garrafa", "saco", "pote", "cartela", "rolo", "frasco",
    "tubo", "barra", "maco", "bandeja", "fardo", "vidro", "copo", "galao", "peca", "pedaco", "cabeca", "pe", "dente", "cacho",
    "penca",
];
const LIGACOES: &[&str] = &["de", "do", "da", "dos", "das"];
/// Um começo de nome que termina assim ainda não diz qual é o produto.
const INCOMPLETOS: &[&str] = &["de", "do", "da", "em", "com", "sem", "para", "ao", "a", "e"];
const MAIOR_NOME: usize = 12;

fn por_extenso(norm: &str) -> Option<f32> {
    NUMEROS.iter().find(|(nome, _)| *nome == norm).map(|(_, n)| *n)
}

fn numero(norm: &str) -> Option<f32> {
    por_extenso(norm).or_else(|| norm.starts_with(|c: char| c.is_ascii_digit()).then(|| norm.replace(',', ".").parse().ok())?)
}

/// "Vinte e cinco" vira "25". Em "cerveja 20 e 6 pães", com algarismos, são dois números.
fn juntar_numeros(palavras: Vec<String>) -> Vec<String> {
    let mut lista: Vec<String> = vec![];
    for p in palavras {
        if let [.., dezena, e] = &lista[..]
            && normalizar(e) == "e"
            && let Some(d) = por_extenso(&normalizar(dezena)).filter(|d| *d >= 20.)
            && let norm = normalizar(&p)
            && let Some(u) = por_extenso(&norm).or(["um", "uma"].contains(&norm.as_str()).then_some(1.))
            && (1. ..if d < 100. { 10. } else { 100. }).contains(&u)
        {
            lista.truncate(lista.len() - 2);
            lista.push((d + u).to_string());
        } else {
            lista.push(p);
        }
    }
    lista
}

/// Quantas palavras do começo formam um nome conhecido; 0 se nenhuma.
fn nome_no_comeco(raiz: &[String], da_lista: &HashSet<String>) -> usize {
    // "Queijo" é um nome; "pão de" e "caixa", não.
    let geral = |k: &str| {
        let fim = k.rsplit(' ').next().unwrap_or(k);
        let solto = INCOMPLETOS.contains(&fim) || MEDIDAS.contains(&k) || EMBALAGENS.contains(&k) || numero(k).is_some();
        VOCABULARIO.comecos.contains_key(k) && !solto
    };
    let conhecido = |k: &str| da_lista.contains(k) || VOCABULARIO.exatos.contains_key(k) || geral(k);
    (1..=MAIOR_NOME.min(raiz.len())).rev().find(|n| conhecido(&raiz[..*n].join(" "))).unwrap_or(0)
}

/// "Dois litros de", "meia dúzia de", "3": a quantidade no começo e quantas palavras ela ocupa.
/// `total` conta também o que vem depois de `norm`, e `conhecido` diz se há um produto naquela posição.
fn quantidade(norm: &[String], total: usize, conhecido: impl Fn(usize) -> bool) -> (Option<u32>, usize) {
    let (mut n, mut i) = (None, 0);
    while let Some(p) = norm.get(i) {
        match numero(p) {
            Some(x) => n = Some(x),
            None if MUITO.contains(&p.as_str()) => {}
            None => break,
        }
        i += 1;
    }
    let ligacao = |i: usize| usize::from(norm.get(i).is_some_and(|p| LIGACOES.contains(&p.as_str())));
    if let Some(unidade) = norm.get(i).map(|p| singular(p)) {
        let medida = MEDIDAS.contains(&unidade.as_str()) && i + 1 < total;
        if medida || (EMBALAGENS.contains(&unidade.as_str()) && conhecido(i + 1 + ligacao(i + 1))) {
            match unidade.as_str() {
                "duzia" => n = Some(n.unwrap_or(1.) * 12.),
                // "500 gramas de queijo" não são 500 queijos.
                "grama" | "g" | "ml" => n = None,
                _ => {}
            }
            i += 1;
        }
    }
    i += ligacao(i);
    // shortcut: a lista só tem números inteiros, então "1,5 kg" vira 2. Trocar se um dia houver medida.
    (n.map(|n| (n.ceil() as u32).clamp(1, MAX_QTD)), i)
}

/// "2kg" são duas palavras; "7up", uma só.
fn separar_unidade(palavra: &str) -> Vec<&str> {
    let (numero, unidade) = palavra.split_at(palavra.find(char::is_alphabetic).unwrap_or(0));
    let separar = numero.starts_with(|c: char| c.is_ascii_digit()) && MEDIDAS.contains(&singular(&normalizar(unidade)).as_str());
    if separar { vec![numero, unidade] } else { vec![palavra] }
}

enum Parte {
    Palavra { norm: String, texto: String },
    Conhecido(String),
}

enum Trecho {
    /// Verdadeiro se foi comprado.
    Verbo(bool),
    Nome(String, Option<u32>),
    Separador,
}

/// Separa a quantidade do nome. Devolve None se não sobrou nome.
fn fechar_nome(partes: &mut Vec<Parte>) -> Option<Trecho> {
    let partes = std::mem::take(partes);
    let norm: Vec<String> = partes
        .iter()
        .map_while(|p| if let Parte::Palavra { norm, .. } = p { Some(norm.clone()) } else { None })
        .collect();
    let (mut qtd, usadas) = quantidade(&norm, partes.len(), |i| matches!(partes.get(i), Some(Parte::Conhecido(_))));
    let mut nome = &partes[usadas..];
    // "Arroz 2". Número grande é parte do nome, como no filtro de café 103.
    if let [Parte::Conhecido(_), Parte::Palavra { norm, .. }] = nome
        && let Some(n) = numero(norm).filter(|n| qtd.is_none() && *n < 100.)
    {
        (qtd, nome) = (Some((n.ceil() as u32).max(1)), &nome[..1]);
    }
    let textos = nome.iter().map(|(Parte::Palavra { texto, .. } | Parte::Conhecido(texto))| texto.as_str());
    let nome = textos.collect::<Vec<_>>().join(" ");
    (!chave(&nome).is_empty()).then_some(Trecho::Nome(nome, qtd))
}

/// Palavras da frase, com a pontuação separada. A vírgula de "1,5" fica no número.
fn palavras(frase: &str) -> Vec<String> {
    let letras: Vec<char> = frase.chars().collect();
    let digito = |i: Option<usize>| i.and_then(|i| letras.get(i)).is_some_and(char::is_ascii_digit);
    let mut lista = vec![];
    let mut atual = String::new();
    for (i, &c) in letras.iter().enumerate() {
        let no_numero = matches!(c, ',' | '.') && digito(i.checked_sub(1)) && digito(Some(i + 1));
        let na_palavra = c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(&c) || (c == '\'' && !atual.is_empty());
        if na_palavra || no_numero {
            atual.push(c);
            continue;
        }
        lista.push(std::mem::take(&mut atual));
        if matches!(c, ',' | '.' | ';' | '\n') {
            lista.push(if c == '\n' { ",".into() } else { c.to_string() });
        }
    }
    lista.push(atual);
    juntar_numeros(lista.iter().filter(|p| !p.is_empty()).flat_map(|p| separar_unidade(p)).map(String::from).collect())
}

/// "Acabou o arroz, comprei dois leites" vira [1 Arroz para comprar, 2 Leites comprados].
pub fn interpretar(frase: &str, itens: &[Item]) -> Vec<Item> {
    let palavras = palavras(frase);
    let norm: Vec<String> = palavras.iter().map(|p| normalizar(p)).collect();
    let raiz: Vec<String> = norm.iter().map(|p| singular(p)).collect();
    let da_lista: HashSet<String> = itens.iter().map(|i| chave(&i.nome)).collect();

    // As duas devolvem quantas palavras casaram a partir de i; 0 se nenhuma.
    let nome_em = |i: usize| nome_no_comeco(raiz.get(i..).unwrap_or_default(), &da_lista);
    let maior_em = |frases: &[&str], i: usize| {
        let casa = |f: &&str| {
            let n = f.split(' ').count();
            if f.split(' ').enumerate().all(|(j, p)| norm.get(i + j).is_some_and(|x| x == p)) { n } else { 0 }
        };
        frases.iter().map(casa).max().unwrap_or(0)
    };

    // Passo 1: a frase vira uma sequência de verbos, nomes e separadores.
    let mut seq: Vec<Trecho> = vec![];
    let mut partes: Vec<Parte> = vec![];
    let mut i = 0;
    while i < palavras.len() {
        let (nome, comprar, comprado, sobra) =
            (nome_em(i), maior_em(COMPRAR, i), maior_em(COMPRADO, i), maior_em(SOBRAS, i));
        if nome > 0 {
            if matches!(partes.last(), Some(Parte::Conhecido(_))) {
                seq.extend(fechar_nome(&mut partes));
            }
            partes.push(Parte::Conhecido(palavras[i..i + nome].join(" ")));
            i += nome;
        } else if comprar.max(comprado) > 0 {
            seq.extend(fechar_nome(&mut partes));
            seq.push(Trecho::Verbo(comprado > comprar));
            i += comprar.max(comprado);
        } else if sobra > 0 {
            i += sobra;
        } else {
            let p = norm[i].as_str();
            let separador = SEPARADORES.contains(&p);
            if separador || ARTIGOS.contains(&p) {
                seq.extend(fechar_nome(&mut partes));
                seq.extend(separador.then_some(Trecho::Separador));
            } else {
                // "Arroz dois leites": o número já é do próximo produto.
                let depois = i + quantidade(&norm[i..], norm.len() - i, |j| nome_em(i + j) > 0).1;
                if numero(p).is_some() && matches!(partes.last(), Some(Parte::Conhecido(_))) && nome_em(depois) > 0 {
                    seq.extend(fechar_nome(&mut partes));
                }
                partes.push(Parte::Palavra { norm: norm[i].clone(), texto: palavras[i].clone() });
            }
            i += 1;
        }
    }
    seq.extend(fechar_nome(&mut partes));

    // Passo 2: cada nome recebe o verbo colado depois dele; senão, o último que veio antes.
    let verbo = |i: usize| match seq.get(i) {
        Some(Trecho::Verbo(comprado)) => Some(*comprado),
        _ => None,
    };
    let abre_lista = |i: usize| verbo(i).filter(|_| matches!(seq.get(i + 1), Some(Trecho::Nome(..))));
    let mut atual = None;
    let mut resultado: Vec<Item> = vec![];
    for (i, trecho) in seq.iter().enumerate() {
        atual = abre_lista(i).or(atual);
        let Trecho::Nome(nome, qtd) = trecho else { continue };
        let colado = verbo(i + 1).filter(|_| abre_lista(i + 1).is_none());
        // "Arroz e feijão acabaram". Em "arroz, comprei leite", o verbo já é do leite.
        let depois = || (i..seq.len()).filter(|k| abre_lista(*k).is_none()).find_map(verbo);
        let comprado = colado.or(atual).or_else(depois).unwrap_or(false);
        por_na_lista(&mut resultado, montar_item(nome, *qtd, comprado, itens));
    }
    resultado
}

#[cfg(test)]
mod testes {
    use super::*;

    fn comprar(qtd: u32, nome: &str) -> Item {
        montar_item(nome, Some(qtd), false, &[])
    }

    /// "2 Arroz" para comprar e "+1 Leite" se comprado.
    fn resumo(itens: &[Item]) -> Vec<String> {
        itens.iter().map(|i| format!("{}{} {}", if i.comprado { "+" } else { "" }, i.qtd, i.nome)).collect()
    }

    #[test]
    fn plural_acento_hifen_e_maiuscula_nao_criam_repetido() {
        for (a, b) in [("PÃES", "pão"), ("Limões", "limao"), ("Cereais", "cereal"), ("Bombons", "bombom"), ("Talheres", "talher"), ("Couve-Flor", "couve flor")] {
            assert_eq!(chave(a), chave(b));
        }
        let mut itens = vec![comprar(1, "Ovos")];
        por_na_lista(&mut itens, comprar(6, "ovo"));
        assert_eq!(resumo(&itens), ["6 Ovo"]);
    }

    #[test]
    fn nome_geral_vai_para_a_secao_certa() {
        for (nome, secao) in [
            ("arroz", "Grãos e Farinhas"),
            ("queijo", "Frios e Embutidos"),
            ("leite", "Laticínios e Ovos"),
            ("pão de mel", "Padaria"),
            ("carne", "Carne Bovina"),
            ("carne de porco", "Carne Suína"),
            ("peixe", "Peixaria"),
            ("esponja", "Limpeza"),
            ("água", "Bebidas"),
            ("sal", "Temperos"),
            ("chocolate", "Doces e Biscoitos"),
            ("papel higiênico", "Higiene Pessoal"),
            ("vela de sete dias", "Utilidades Domésticas"),
            ("incenso de canela", OUTROS),
        ] {
            assert_eq!(reconhecer(nome, &[]), (limpar_nome(nome), secao));
        }
        assert_eq!(reconhecer("coca-cola 2 litros", &[]), ("Coca-cola 2 litros".into(), "Bebidas"));
        // Nome completo, sem os parênteses e apelido levam ao produto do arquivo.
        for nome in ["Macarrão Instantâneo (Miojo)", "macarrão instantâneo", "miojo"] {
            assert_eq!(reconhecer(nome, &[]).0, "Macarrão Instantâneo (Miojo)");
        }
    }

    #[test]
    fn comprado_vai_para_o_fim_e_volta() {
        let mut itens = vec![comprar(1, "Abacate"), comprar(2, "Chuchu"), comprar(3, "Detergente")];
        alternar_comprado(&mut itens, "Chuchu");
        alternar_comprado(&mut itens, "Abacate");
        assert_eq!(resumo(&itens), ["3 Detergente", "+2 Chuchu", "+1 Abacate"]);
        alternar_comprado(&mut itens, "Chuchu");
        assert_eq!(resumo(&itens), ["3 Detergente", "+1 Abacate", "2 Chuchu"]);
        assert_eq!(texto_da_lista(&itens), "*Lista de compras*\n\n*Legumes e Verduras*\n- 2 x Chuchu\n\n*Limpeza*\n- 3 x Detergente");
    }

    #[test]
    fn frases() {
        let casos: &[(&str, &[&str])] = &[
            ("Acabou o arroz e o detergente, comprei leite.", &["1 Arroz", "1 Detergente", "+1 Leite"]),
            ("acabou o arroz e o detergente comprei leite", &["1 Arroz", "1 Detergente", "+1 Leite"]),
            ("o arroz acabou e o leite está acabando", &["1 Arroz", "1 Leite"]),
            ("acabou o arroz comprei o feijão", &["1 Arroz", "+1 Feijão"]),
            ("arroz, feijão e café acabaram", &["1 Arroz", "1 Feijão", "1 Café"]),
            ("acabou arroz feijão macarrão", &["1 Arroz", "1 Feijão", "1 Macarrão"]),
            // Quantidade
            ("duas cenouras", &["2 Cenoura"]),
            ("duas cenouras e um arroz, comprei leite", &["2 Cenoura", "1 Arroz", "+1 Leite"]),
            ("preciso de 3 abacates e uma dúzia de ovos", &["3 Abacate", "12 Ovos"]),
            ("meia dúzia de ovos", &["6 Ovos"]),
            ("comprei dois litros de leite e um pacote de café", &["+2 Leite", "+1 Café"]),
            ("comprei 2 leites e 1,5 kg de carne", &["+2 Leites", "+2 Carne"]),
            ("arroz dois leites três cafés", &["1 Arroz", "2 Leites", "3 Cafés"]),
            ("arroz 2, feijão 3", &["2 Arroz", "3 Feijão"]),
            ("filtro de café 103", &["1 Filtro de café 103"]),
            ("uma barra de chocolate e um saco de arroz", &["1 Chocolate", "1 Arroz"]),
            ("pilha 9 volts", &["1 Pilha 9 volts"]),
            ("99999 velas", &["999 Vela"]),
            ("500 gramas de queijo, 300ml de leite de coco", &["1 Queijo", "1 Leite de Coco"]),
            ("trezentas gramas de presunto e 2kg de batata", &["1 Presunto", "2 Batata"]),
            ("um quilo e meio de carne e meia dúzia de ovos", &["1 Carne", "6 Ovos"]),
            ("vinte e cinco ovos e trinta e uma laranjas", &["25 Ovos", "31 Laranjas"]),
            ("cerveja 20 e 6 pães", &["20 Cerveja", "6 Pães"]),
            ("duzentos e cinquenta gramas de presunto e um copo", &["1 Presunto", "1 Copo"]),
            ("um pé de alface, duas cabeças de alho e um cacho de uva", &["1 Alface", "2 Alho", "1 Uva"]),
            ("dois copos de requeijão, dois copos e meia dúzia de incensos", &["2 Requeijão", "2 Copos", "6 Incensos"]),
            ("pé de moleque, pé de porco, copo de vidro e garrafa térmica", &["1 Pé de moleque", "1 Pé de porco", "1 Copo de vidro", "1 Garrafa térmica"]),
            // Nomes que contêm outros
            ("acabou o creme de leite", &["1 Creme de Leite (Caixinha/Lata)"]),
            ("acabou o leite sem lactose e o saco de lixo", &["1 Leite Sem Lactose", "1 Saco de Lixo (15L / 30L / 50L / 100L)"]),
            ("acabou o feijão preto e a água com gás", &["1 Feijão Preto", "1 Água com Gás"]),
            ("acabou sal alho e pimenta do reino", &["1 Sal", "1 Alho", "1 Pimenta-do-Reino Moída"]),
            ("comprei pão de hambúrguer, queijo mussarela e tangerina", &["+1 Pão de Hambúrguer", "+1 Queijo Mussarela", "+1 Bergamota / Tangerina / Mexerica"]),
            ("biscoito água e sal", &["1 Biscoito Água e Sal / Cream Cracker"]),
            ("acabou o suco de laranja", &["1 Suco de laranja"]),
            ("acabou o incenso de canela", &["1 Incenso de canela"]),
            // Jeitos de falar
            ("não tem mais pão", &["1 Pão"]),
            ("não acabou o arroz", &["+1 Arroz"]),
            ("tem pouco óleo", &["1 Óleo"]),
            ("tenho que comprar miojo", &["1 Macarrão Instantâneo (Miojo)"]),
            ("acabei de comprar cândida", &["+1 Água Sanitária"]),
            ("acho que acabou o café lá em casa", &["1 Café"]),
            ("acabou o arroz, comprei arroz", &["+1 Arroz"]),
            ("bota aí três cervejas e anota dezoito pães", &["3 Cervejas", "18 Pães"]),
            ("vou precisar de café, coloca na lista de compras por favor", &["1 Café"]),
            ("estou precisando de leite, vamos comprar pão", &["1 Leite", "1 Pão"]),
            ("comprei tudo", &[]),
            ("acabou", &[]),
            ("", &[]),
            ("!!! ,,, |", &[]),
        ];
        for (frase, esperado) in casos {
            assert_eq!(resumo(&interpretar(frase, &[])), *esperado, "frase: {frase}");
        }
    }

    #[test]
    fn todo_produto_pode_ser_falado_com_quantidade() {
        for p in PRODUTOS.iter() {
            // Se dois produtos só diferem nos parênteses, a fala leva ao primeiro.
            let nome = PRODUTOS.iter().find(|q| q.nome_falado() == p.nome_falado()).unwrap().nome;
            for falado in [p.nome_falado()].iter().chain(&p.apelidos) {
                let r = |frase: String| resumo(&interpretar(&frase, &[]));
                assert_eq!(r(format!("comprei {falado}")), [format!("+1 {nome}")]);
                assert_eq!(r(format!("dois {falado}, comprei leite")), [format!("2 {nome}"), "+1 Leite".into()]);
            }
        }
    }

    #[test]
    fn frase_aproveita_o_que_esta_na_lista() {
        let itens = [comprar(3, "Leite Integral (Caixa/Garrafa)"), comprar(2, "Queijo e presunto"), comprar(4, "Abacate")];
        let r = |frase: &str| resumo(&interpretar(frase, &itens));
        assert_eq!(r("comprei leite"), ["+3 Leite Integral (Caixa/Garrafa)"]);
        assert_eq!(r("acabou o leite"), ["1 Leite"]);
        assert_eq!(r("comprei o queijo e presunto"), ["+2 Queijo e presunto"]);
        assert_eq!(r("acabou o abacate"), ["4 Abacate"]);
        assert_eq!(r("acabou 1 abacate"), ["1 Abacate"]);
    }

    #[test]
    fn outro_item_aceita_quantidade() {
        let r = |texto: &str| item_escrito(texto, &[]).map(|i| format!("{} {}", i.qtd, i.nome));
        assert_eq!(r("2 velas").unwrap(), "2 Vela");
        assert_eq!(r("2 kg de carne").unwrap(), "2 Carne");
        assert_eq!(r("3kg de carne (moída)").unwrap(), "3 Carne (moída)");
        assert_eq!(r("2 garrafas de coca-cola").unwrap(), "2 Refrigerante Cola");
        assert_eq!(r("2 garrafas térmicas").unwrap(), "2 Garrafas térmicas");
        assert_eq!(r("papel A4 para a escola").unwrap(), "1 Papel A4 para a escola");
        assert_eq!(r("Dois Amores").unwrap(), "1 Dois Amores");
        assert_eq!(r("7up").unwrap(), "1 7up");
        for vazio in ["", "  ", "|", "3", "!!"] {
            assert_eq!(r(vazio), None, "{vazio}");
        }
    }

    #[test]
    fn arquivo_volta_igual() {
        let mut itens = vec![comprar(2, "Arroz Agulhinha / Branco"), comprar(12, "ovos"), comprar(1, "incenso")];
        alternar_comprado(&mut itens, "ovos");
        assert_eq!(ler_arquivo(&gerar_arquivo(&itens)), Some(itens.clone()));
        assert_eq!(ler_arquivo(&gerar_arquivo(&itens).replace('\n', "\r\n")), Some(itens));
        assert_eq!(ler_arquivo(&gerar_arquivo(&[])), Some(vec![]));
    }

    #[test]
    fn arquivo_estranho_e_recusado_e_linha_ruim_e_ignorada() {
        for ruim in ["", "oi", "2 | Comprar | Arroz", "TEM EM CASA", "TEM EM CASA | 3"] {
            assert_eq!(ler_arquivo(ruim), None, "{ruim}");
        }
        let r = ler_arquivo("TEM EM CASA | 2\nlixo\n0 | Comprar | Vela\n5 | Comprado | vela\nx | Comprar | Sal\n1 | Comprar | \n9 | Outro | Alho");
        assert_eq!(resumo(&r.unwrap()), ["1 Vela", "1 Sal"]);
    }

    #[test]
    fn versao_antiga_traz_so_o_que_faltava_comprar() {
        let antigo = "TEM EM CASA | 1 | 5 | 7\nArroz | Mercearia | Acabou | 3\nLeite | Geladeira e carnes | Acabando | 0\nCafé | Mercearia | Tem | 9\nMacarrão instantâneo | Mercearia | Acabou | 0";
        assert_eq!(resumo(&ler_arquivo(antigo).unwrap()), ["1 Arroz", "1 Leite", "1 Macarrão Instantâneo (Miojo)"]);
    }

    #[test]
    fn nome_digitado_e_limpo() {
        assert_eq!(limpar_nome("  vela |  de   sete dias "), "Vela de sete dias");
        assert_eq!(limpar_nome(" | "), "");
        assert_eq!(limpar_nome(&"é".repeat(99)).chars().count(), MAX_NOME);
    }
}
