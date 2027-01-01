//! Regras do app, sem nada de tela. Datas em segundos desde 1970.

use crate::produtos::{CATALOGO, OUTROS, produtos};

const MAX_RONDA: usize = 15;
const DESCANSO_DA_RONDA: u64 = 12 * 3600;
const MAX_NOME: usize = 60;
const TITULO_DA_COPIA: &str = "TEM EM CASA";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Tem,
    Acabando,
    Acabou,
}

impl Estado {
    const TODOS: [Estado; 3] = [Estado::Tem, Estado::Acabando, Estado::Acabou];

    pub fn nome(self) -> &'static str {
        match self {
            Estado::Tem => "Tem",
            Estado::Acabando => "Acabando",
            Estado::Acabou => "Acabou",
        }
    }

    pub fn proximo(self) -> Self {
        match self {
            Estado::Tem => Estado::Acabando,
            Estado::Acabando => Estado::Acabou,
            Estado::Acabou => Estado::Tem,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub nome: String,
    pub cat: &'static str,
    pub estado: Estado,
    /// Última vez que alguém confirmou o estado; 0 é nunca.
    pub visto: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Casa {
    pub itens: Vec<Item>,
    pub criada_em: u64,
    pub ultima_copia: u64,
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
    for (plural, um) in [("oes", "ao"), ("aes", "ao"), ("aos", "ao"), ("eis", "el"), ("s", "")] {
        if let Some(raiz) = palavra.strip_suffix(plural) {
            return format!("{raiz}{um}");
        }
    }
    palavra.to_string()
}

/// Identidade do item: nomes que só diferem em acento, maiúscula ou plural são o mesmo.
pub fn chave(nome: &str) -> String {
    normalizar(nome).split_whitespace().map(singular).collect::<Vec<_>>().join(" ")
}

/// Tira espaços repetidos e o "|" que separa os campos na cópia, e limita o tamanho.
pub fn limpar_nome(nome: &str) -> String {
    let nome = nome.replace('|', " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let nome: String = nome.chars().take(MAX_NOME).collect();
    let mut letras = nome.trim().chars();
    letras.next().map(|c| c.to_uppercase().chain(letras).collect()).unwrap_or_default()
}

pub fn categoria(nome: &str) -> &'static str {
    CATALOGO.iter().map(|(c, _)| *c).find(|c| *c == nome).unwrap_or(OUTROS)
}

pub fn posicao(itens: &[Item], nome: &str) -> Option<usize> {
    let k = chave(nome);
    itens.iter().position(|i| chave(&i.nome) == k)
}

/// Muda o estado do item ou acrescenta, se ainda não existe na casa.
pub fn marcar(itens: &mut Vec<Item>, nome: &str, cat: &'static str, estado: Estado, agora: u64) {
    match posicao(itens, nome) {
        Some(i) => (itens[i].estado, itens[i].visto) = (estado, agora),
        None => itens.push(Item { nome: nome.to_string(), cat, estado, visto: agora }),
    }
}

/// Os itens escolhidos, na ordem das seções do catálogo. Seção sem item não aparece.
pub fn por_secao(itens: &[Item], escolher: impl Fn(&Item) -> bool) -> Vec<(&'static str, Vec<&Item>)> {
    let secao = |cat| {
        let mut grupo: Vec<_> = itens.iter().filter(|i| i.cat == cat && escolher(i)).collect();
        grupo.sort_by_key(|i| normalizar(&i.nome));
        (cat, grupo)
    };
    CATALOGO.iter().map(|(cat, _)| secao(*cat)).filter(|(_, grupo)| !grupo.is_empty()).collect()
}

/// Nomes dos itens a perguntar: os que estão há mais tempo sem confirmação.
pub fn ronda(itens: &[Item], agora: u64) -> Vec<String> {
    let mut lista: Vec<_> = itens
        .iter()
        .filter(|i| i.estado != Estado::Acabou && agora.saturating_sub(i.visto) > DESCANSO_DA_RONDA)
        .collect();
    lista.sort_by_key(|i| i.visto);
    lista.into_iter().take(MAX_RONDA).map(|i| i.nome.clone()).collect()
}

pub fn texto_da_lista(itens: &[Item]) -> String {
    let mut texto = "*Lista de compras*".to_string();
    for (cat, grupo) in por_secao(itens, |i| i.estado != Estado::Tem) {
        texto += &format!("\n\n*{cat}*");
        for i in grupo {
            texto += &format!("\n- {}{}", i.nome, if i.estado == Estado::Acabando { " (acabando)" } else { "" });
        }
    }
    texto
}

// ---------- Cópia e arquivo gravado (mesmo formato) ----------

pub fn gerar_copia(casa: &Casa) -> String {
    let mut texto = format!("{TITULO_DA_COPIA} | 1 | {} | {}", casa.criada_em, casa.ultima_copia);
    for i in &casa.itens {
        texto += &format!("\n{} | {} | {} | {}", i.nome, i.cat, i.estado.nome(), i.visto);
    }
    texto
}

/// Lê a cópia ou o arquivo gravado. Devolve None se o texto não for deste app.
pub fn ler_copia(texto: &str, agora: u64) -> Option<Casa> {
    let data = |campo: Option<&str>| campo.and_then(|c| c.trim().parse().ok()).filter(|d| *d <= agora).unwrap_or(0);
    let mut linhas = texto.trim_start_matches('\u{feff}').trim().lines();
    let mut titulo = linhas.next()?.split('|');
    if titulo.next()?.trim() != TITULO_DA_COPIA || titulo.next()?.trim() != "1" {
        return None;
    }
    let mut casa = Casa { criada_em: data(titulo.next()), ultima_copia: data(titulo.next()), itens: vec![] };
    for linha in linhas {
        let mut campos = linha.split('|');
        let nome = limpar_nome(campos.next().unwrap_or_default());
        let (Some(cat), Some(estado)) = (campos.next(), campos.next()) else { continue };
        let Some(estado) = Estado::TODOS.into_iter().find(|e| e.nome() == estado.trim()) else { continue };
        if nome.is_empty() || posicao(&casa.itens, &nome).is_some() {
            continue;
        }
        casa.itens.push(Item { nome, cat: categoria(cat.trim()), estado, visto: data(campos.next()) });
    }
    Some(casa)
}

// ---------- Frase falada ou escrita ----------

const GATILHOS: &[(Estado, &[&str])] = &[
    (
        Estado::Acabou,
        &[
            "acabou", "acabaram", "terminou", "terminaram", "nao tem", "nao tem mais", "nao tenho", "nao tenho mais",
            "falta", "faltam", "faltou", "faltando", "esta faltando", "ta faltando", "estou sem", "to sem",
            "fiquei sem", "preciso", "preciso comprar", "precisa", "precisa comprar", "comprar", "tem que comprar",
            "tenho que comprar", "nao comprei",
        ],
    ),
    (
        Estado::Acabando,
        &[
            "acabando", "esta acabando", "ta acabando", "estao acabando", "tao acabando", "quase acabando",
            "esta quase acabando", "ta quase acabando", "no fim", "esta no fim", "ta no fim", "pouco", "pouca",
            "poucos", "poucas", "tem pouco", "tem pouca", "tem poucos", "tem poucas", "esta pouco", "ta pouco",
        ],
    ),
    (
        Estado::Tem,
        &[
            "tem", "tenho", "ainda tem", "ainda tenho", "comprei", "compramos", "chegou", "chegaram", "trouxe",
            "acabei de comprar", "acabou de chegar", "nao acabou", "nao acabaram", "nao esta acabando",
            "nao ta acabando",
        ],
    ),
];
const SOBRAS: &[&str] = &[
    "la em casa", "aqui em casa", "em casa", "acho", "que", "eu", "ja", "tambem", "aqui", "hoje", "mais", "so", "la",
];
const SEPARADORES: &[&str] = &[",", ".", ";", "e", "mas"];
const ARTIGOS: &[&str] = &["o", "a", "os", "as", "um", "uma"];
const QUANTIDADES: &[&str] = &[
    "dois", "duas", "tres", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "doze", "meio", "meia", "muito",
    "muita", "muitos", "muitas", "bastante",
];
const UNIDADES: &[&str] = &[
    "quilo", "kg", "grama", "g", "litro", "l", "ml", "pacote", "caixa", "lata", "garrafa", "saco", "pote", "unidade",
    "duzia", "cartela", "rolo", "frasco", "tubo", "barra",
];
const LIGACOES: &[&str] = &["de", "do", "da", "dos", "das"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Produto {
    pub nome: String,
    pub cat: &'static str,
    pub novo: bool,
}

/// Nomes que o app conhece: os itens da casa e, depois, o catálogo com os apelidos.
fn conhecidos(itens: &[Item]) -> Vec<(String, Produto)> {
    let mut nomes: Vec<(String, Produto)> = itens
        .iter()
        .map(|i| (chave(&i.nome), Produto { nome: i.nome.clone(), cat: i.cat, novo: false }))
        .collect();
    for p in produtos() {
        let k = chave(p.nome);
        let alvo = nomes.iter().find(|(n, _)| *n == k).map(|(_, alvo)| alvo.clone());
        let alvo = alvo.unwrap_or(Produto { nome: p.nome.to_string(), cat: p.cat, novo: true });
        for n in std::iter::once(p.nome).chain(p.apelidos) {
            let k = chave(n);
            if !nomes.iter().any(|(n, _)| *n == k) {
                nomes.push((k, alvo.clone()));
            }
        }
    }
    nomes
}

pub fn reconhecer(nome: &str, itens: &[Item]) -> Produto {
    let k = chave(nome);
    conhecidos(itens)
        .into_iter()
        .find(|(n, _)| *n == k)
        .map(|(_, p)| p)
        .unwrap_or_else(|| Produto { nome: limpar_nome(nome), cat: OUTROS, novo: true })
}

enum Parte {
    Palavra { norm: String, texto: String },
    Conhecido { produto: Produto, texto: String },
}

enum Trecho {
    Verbo(Estado),
    Nome(Produto),
    Separador,
}

/// Tira "dois litros de" do começo e devolve o produto, ou None se não sobrou nada.
fn fechar_nome(partes: &mut Vec<Parte>, itens: &[Item]) -> Option<Produto> {
    let partes = std::mem::take(partes);
    let mut p = &partes[..];
    let comeca = |p: &[Parte], regra: &dyn Fn(&str) -> bool| matches!(p.first(), Some(Parte::Palavra { norm, .. }) if regra(norm));
    while comeca(p, &|n| QUANTIDADES.contains(&n) || n.chars().all(|c| c.is_ascii_digit())) {
        p = &p[1..];
    }
    if p.len() > 1 && comeca(p, &|n| UNIDADES.contains(&singular(n).as_str()) || UNIDADES.contains(&n)) {
        p = &p[1..];
    }
    if comeca(p, &|n| LIGACOES.contains(&n)) {
        p = &p[1..];
    }
    match p {
        [] => None,
        [Parte::Conhecido { produto, .. }] => Some(produto.clone()),
        _ => {
            let textos = p.iter().map(|x| match x {
                Parte::Palavra { texto, .. } | Parte::Conhecido { texto, .. } => texto.as_str(),
            });
            let nome = textos.collect::<Vec<_>>().join(" ");
            Some(reconhecer(&nome, itens)).filter(|p| !p.nome.is_empty())
        }
    }
}

/// Palavras da frase, com a pontuação separada.
fn palavras(frase: &str) -> Vec<String> {
    let mut lista = vec![];
    for pedaco in frase.replace('\n', " , ").split_whitespace() {
        let mut atual = String::new();
        for c in pedaco.chars() {
            if c.is_alphanumeric() || (matches!(c, '-' | '\'') && !atual.is_empty()) || ('\u{300}'..='\u{36f}').contains(&c) {
                atual.push(c);
            } else {
                lista.extend((!atual.is_empty()).then(|| std::mem::take(&mut atual)));
                if matches!(c, ',' | '.' | ';') {
                    lista.push(c.to_string());
                }
            }
        }
        lista.extend((!atual.is_empty()).then_some(atual));
    }
    lista
}

/// "Acabou o arroz, comprei leite" vira [(Arroz, Acabou), (Leite, Tem)].
pub fn interpretar(frase: &str, itens: &[Item]) -> Vec<(Produto, Estado)> {
    let palavras = palavras(frase);
    let norm: Vec<String> = palavras.iter().map(|p| normalizar(p)).collect();
    let raiz: Vec<String> = norm.iter().map(|p| singular(p)).collect();
    // Devolve quantas palavras casaram a partir de i; 0 se nenhuma.
    let casa = |lista: &[String], trecho: &str, i: usize| {
        let n = trecho.split(' ').count();
        let igual = trecho.split(' ').enumerate().all(|(j, p)| lista.get(i + j).is_some_and(|x| x == p));
        if igual { n } else { 0 }
    };
    let nomes = conhecidos(itens);

    // Passo 1: a frase vira uma sequência de verbos, nomes e separadores.
    let mut seq: Vec<Trecho> = vec![];
    let mut partes: Vec<Parte> = vec![];
    let mut i = 0;
    while i < palavras.len() {
        let nome = nomes.iter().map(|(k, p)| (casa(&raiz, k, i), p)).max_by_key(|(n, _)| *n).filter(|(n, _)| *n > 0);
        let verbo = GATILHOS
            .iter()
            .flat_map(|(e, frases)| frases.iter().map(|f| (casa(&norm, f, i), *e)))
            .max_by_key(|(n, _)| *n)
            .filter(|(n, _)| *n > 0);
        let sobra = SOBRAS.iter().map(|s| casa(&norm, s, i)).max().unwrap_or(0);
        if let Some((n, produto)) = nome {
            if matches!(partes.last(), Some(Parte::Conhecido { .. })) {
                seq.extend(fechar_nome(&mut partes, itens).map(Trecho::Nome));
            }
            partes.push(Parte::Conhecido { produto: produto.clone(), texto: palavras[i..i + n].join(" ") });
            i += n;
        } else if let Some((n, estado)) = verbo {
            seq.extend(fechar_nome(&mut partes, itens).map(Trecho::Nome));
            seq.push(Trecho::Verbo(estado));
            i += n;
        } else if sobra > 0 {
            i += sobra;
        } else {
            let separador = SEPARADORES.contains(&norm[i].as_str());
            if separador || ARTIGOS.contains(&norm[i].as_str()) {
                seq.extend(fechar_nome(&mut partes, itens).map(Trecho::Nome));
                seq.extend(separador.then_some(Trecho::Separador));
            } else {
                partes.push(Parte::Palavra { norm: norm[i].clone(), texto: palavras[i].clone() });
            }
            i += 1;
        }
    }
    seq.extend(fechar_nome(&mut partes, itens).map(Trecho::Nome));

    // Passo 2: cada nome recebe o verbo colado depois dele; senão, o último que veio antes.
    let verbo = |i: usize| match seq.get(i) {
        Some(Trecho::Verbo(e)) => Some(*e),
        _ => None,
    };
    let abre_lista = |i: usize| verbo(i).filter(|_| matches!(seq.get(i + 1), Some(Trecho::Nome(_))));
    let mut atual = None;
    let mut resultado: Vec<(Produto, Estado)> = vec![];
    for (i, trecho) in seq.iter().enumerate() {
        atual = abre_lista(i).or(atual);
        let Trecho::Nome(produto) = trecho else { continue };
        let colado = verbo(i + 1).filter(|_| abre_lista(i + 1).is_none());
        let depois = || (i..seq.len()).find_map(verbo);
        let estado = colado.or(atual).or_else(depois).unwrap_or(Estado::Acabou);
        resultado.retain(|(p, _)| chave(&p.nome) != chave(&produto.nome));
        resultado.push((produto.clone(), estado));
    }
    resultado
}

#[cfg(test)]
mod testes {
    use super::Estado::*;
    use super::*;
    use crate::produtos::comuns;

    const AGORA: u64 = 1_798_804_800;
    const HORA: u64 = 3600;

    fn casa(nomes: &[&str]) -> Vec<Item> {
        let mut itens = vec![];
        for n in nomes {
            let p = reconhecer(n, &[]);
            marcar(&mut itens, &p.nome, p.cat, Tem, 0);
        }
        itens
    }

    #[test]
    fn catalogo_sem_repetidos() {
        let mut vistos = std::collections::HashSet::new();
        assert!((95..=130).contains(&comuns().count()));
        assert!(produtos().count() >= comuns().count() + 500);
        for p in produtos() {
            for n in std::iter::once(p.nome).chain(p.apelidos) {
                // "Cheiro-verde" e "cheiro verde" são chaves diferentes de propósito.
                assert!(vistos.insert(chave(n)), "repetido: {n}");
            }
        }
    }

    /// "Acabou banana maçã" são dois produtos: um nome só pode juntar outros dois nos casos conferidos aqui.
    #[test]
    fn nome_do_catalogo_nao_junta_dois_produtos() {
        let donos: std::collections::BTreeMap<String, &str> =
            produtos().flat_map(|p| std::iter::once(p.nome).chain(p.apelidos).map(move |n| (chave(n), p.nome))).collect();
        let mut ambiguos = vec![];
        for (k, dono) in &donos {
            let partes: Vec<&str> = k.split(' ').collect();
            for i in 1..partes.len() {
                let (a, b) = (partes[..i].join(" "), partes[i..].join(" "));
                let b = b.strip_prefix("e ").unwrap_or(&b);
                // "Queijo mussarela" não confunde: as duas partes levam ao mesmo produto.
                if donos.contains_key(&a) && donos.get(b).is_some_and(|d| d != dono) {
                    ambiguos.push(k.as_str());
                }
            }
        }
        assert_eq!(ambiguos, ["coca cola", "couve manteiga", "pimenta calabresa"]);
    }

    #[test]
    fn plural_acento_e_maiuscula_nao_criam_repetido() {
        assert_eq!(chave("PÃES"), chave("pão"));
        assert_eq!(chave("Limões"), chave("limao"));
        let mut itens = casa(&["Ovos"]);
        marcar(&mut itens, "ovo", OUTROS, Acabou, AGORA);
        assert_eq!(itens.len(), 1);
        assert_eq!((itens[0].nome.as_str(), itens[0].estado), ("Ovos", Acabou));
    }

    #[test]
    fn lista_para_o_whatsapp() {
        let mut itens = casa(&["Arroz", "Café", "Leite"]);
        marcar(&mut itens, "Café", OUTROS, Acabando, AGORA);
        marcar(&mut itens, "Leite", OUTROS, Acabou, AGORA);
        assert_eq!(texto_da_lista(&itens), "*Lista de compras*\n\n*Mercearia*\n- Café (acabando)\n\n*Geladeira e carnes*\n- Leite");
    }

    #[test]
    fn ronda_pergunta_os_mais_antigos() {
        let mut itens: Vec<Item> = (0..20)
            .map(|n| Item { nome: format!("Item {n}"), cat: OUTROS, estado: Tem, visto: AGORA - (100 - n) * 24 * HORA })
            .collect();
        itens[0].estado = Acabou;
        itens[1].visto = AGORA - HORA;
        let r = ronda(&itens, AGORA);
        assert_eq!((r.len(), r[0].as_str()), (15, "Item 2"));
    }

    #[test]
    fn frases() {
        let casos: &[(&str, &[(&str, Estado)])] = &[
            ("Acabou o arroz e o detergente, comprei leite.", &[("Arroz", Acabou), ("Detergente", Acabou), ("Leite", Tem)]),
            ("acabou o arroz e o detergente comprei leite", &[("Arroz", Acabou), ("Detergente", Acabou), ("Leite", Tem)]),
            ("o arroz acabou e o leite está acabando", &[("Arroz", Acabou), ("Leite", Acabando)]),
            ("arroz acabou leite tá acabando", &[("Arroz", Acabou), ("Leite", Acabando)]),
            ("acabou o arroz tá acabando o feijão", &[("Arroz", Acabou), ("Feijão", Acabando)]),
            ("acabou o arroz e o feijão está acabando", &[("Arroz", Acabou), ("Feijão", Acabando)]),
            ("arroz, feijão e café acabaram", &[("Arroz", Acabou), ("Feijão", Acabou), ("Café", Acabou)]),
            ("acabou arroz feijão macarrão", &[("Arroz", Acabou), ("Feijão", Acabou), ("Macarrão", Acabou)]),
            ("comprei dois litros de leite e um pacote de café", &[("Leite", Tem), ("Café", Tem)]),
            ("comprei 2 leites e 1,5 kg de carne", &[("Leite", Tem), ("Carne", Tem)]),
            ("acabou o creme de leite", &[("Creme de leite", Acabou)]),
            ("acabou o leite sem lactose e o saco de lixo", &[("Leite sem lactose", Acabou), ("Saco de lixo", Acabou)]),
            ("não tem mais pão", &[("Pão francês", Acabou)]),
            ("não acabou o arroz", &[("Arroz", Tem)]),
            ("tem pouco óleo", &[("Óleo", Acabando)]),
            ("acabou o feijão preto e a água com gás", &[("Feijão preto", Acabou), ("Água com gás", Acabou)]),
            ("comprei pão de hambúrguer, queijo mussarela e tangerina", &[("Pão de hambúrguer", Tem), ("Queijo muçarela", Tem), ("Mexerica", Tem)]),
            ("acabou sal alho e pimenta do reino", &[("Sal", Acabou), ("Alho", Acabou), ("Pimenta-do-reino", Acabou)]),
            ("tenho que comprar miojo", &[("Macarrão instantâneo", Acabou)]),
            ("acabei de comprar cândida", &[("Água sanitária", Tem)]),
            ("acho que acabou o café lá em casa", &[("Café", Acabou)]),
            ("arroz e leite", &[("Arroz", Acabou), ("Leite", Acabou)]),
            ("acabou o suco de laranja", &[("Suco de laranja", Acabou)]),
            ("acabou o incenso de canela", &[("Incenso de canela", Acabou)]),
            ("acabou o arroz, comprei arroz", &[("Arroz", Tem)]),
            ("acabou", &[]),
            ("", &[]),
            ("!!! ,,, |", &[]),
        ];
        for (frase, esperado) in casos {
            let r = interpretar(frase, &[]);
            let r: Vec<_> = r.iter().map(|(p, e)| (p.nome.as_str(), *e)).collect();
            assert_eq!(r, *esperado, "frase: {frase}");
        }
    }

    #[test]
    fn frase_usa_item_da_casa_mesmo_com_e_no_nome() {
        let mut itens = vec![];
        marcar(&mut itens, "Queijo e presunto", OUTROS, Tem, AGORA);
        let r = interpretar("acabou o queijo e presunto e a vela", &itens);
        let r: Vec<_> = r.iter().map(|(p, _)| (p.nome.as_str(), p.novo)).collect();
        assert_eq!(r, [("Queijo e presunto", false), ("Vela", true)]);
    }

    #[test]
    fn copia_volta_igual() {
        let mut itens = casa(&["Arroz", "Leite"]);
        marcar(&mut itens, "Arroz", OUTROS, Acabou, AGORA);
        let c = Casa { itens, criada_em: 5, ultima_copia: 7 };
        assert_eq!(ler_copia(&gerar_copia(&c), AGORA), Some(c.clone()));
        // Colada do WhatsApp do Windows, com quebras e espaços a mais.
        let colada = format!("\n  {}  \r\n", gerar_copia(&c).replace('\n', "\r\n"));
        assert_eq!(ler_copia(&colada, AGORA), Some(c));
    }

    #[test]
    fn copia_errada_e_recusada_e_linha_ruim_e_ignorada() {
        for ruim in ["", "oi", "Arroz | Mercearia | Tem | 0", "TEM EM CASA | 2 | 0 | 0"] {
            assert_eq!(ler_copia(ruim, AGORA), None, "{ruim}");
        }
        let c = ler_copia(
            "TEM EM CASA | 1 | 99999999999 | x\nlixo\n | Mercearia | Tem | 0\nVela | Inventada | Tem | 99999999999\nvela | Outros | Acabou | 1\nSal | Mercearia | xyz | 0",
            AGORA,
        );
        let vela = Item { nome: "Vela".into(), cat: OUTROS, estado: Tem, visto: 0 };
        assert_eq!(c, Some(Casa { itens: vec![vela], criada_em: 0, ultima_copia: 0 }));
    }

    #[test]
    fn nome_digitado_e_limpo() {
        assert_eq!(limpar_nome("  vela |  de   sete dias "), "Vela de sete dias");
        assert_eq!(limpar_nome(" | "), "");
        assert_eq!(limpar_nome(&"é".repeat(99)).chars().count(), MAX_NOME);
    }
}
