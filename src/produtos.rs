//! Os produtos vêm de `produtos.md`: cada "## Título" é um menu, e cada linha das tabelas, um produto.

use std::sync::LazyLock;

/// Seção da lista de compras para o que não está no arquivo nem se parece com nada dele.
pub const OUTROS: &str = "Outros";

/// Nome mais curto para os títulos que não cabem na tela. O que vem antes de " - " já sai sozinho.
const MENUS: &[(&str, &str)] = &[
    ("Temperos Frescos e Ervas", "Temperos Frescos"),
    ("Bovinos", "Carne Bovina"),
    ("Suínos", "Carne Suína"),
    ("Peixaria e Frutos do Mar", "Peixaria"),
    ("Padaria e Confeitaria", "Padaria"),
    ("Grãos, Cereais e Farinhas", "Grãos e Farinhas"),
    ("Óleos, Azeites e Vinagres", "Óleos e Vinagres"),
    ("Enlatados e Conservas", "Enlatados"),
    ("Temperos, Condimentos e Especiarias", "Temperos"),
    ("Matinais, Cafés e Chás", "Cafés, Chás e Matinais"),
    ("Doces, Biscoitos e Snacks", "Doces e Biscoitos"),
    ("Bebidas Não Alcoólicas", "Bebidas"),
    ("Limpeza e Lavanderia", "Limpeza"),
    ("Utilidades Domésticas e Descartáveis", "Utilidades Domésticas"),
    ("Bebês e Infantil", "Bebês"),
];

/// Palavras gerais que não são o começo de nenhum produto do menu certo.
pub const GERAIS: &[(&str, &str)] = &[
    ("Frutas", "fruta"),
    ("Legumes e Verduras", "verdura/legume/salada"),
    ("Carne Suína", "porco/carne de porco/pé de porco"),
    ("Aves", "galinha/pé de galinha/pé de frango"),
    ("Peixaria", "peixe/filé de peixe"),
    ("Laticínios e Ovos", "danone"),
    ("Doces e Biscoitos", "bolacha/doce/pé de moleque"),
];

/// Outros jeitos de dizer um produto do arquivo, para a fala e a busca.
const APELIDOS: &[(&str, &str)] = &[
    ("Banana Caturra / Nanica", "banana caturra/banana nanica"),
    ("Bergamota / Tangerina / Mexerica", "bergamota/tangerina/mexerica/ponkan"),
    ("Fruta do Conde / Pinha", "fruta do conde/pinha"),
    ("Limão Cravo / Rosa", "limão cravo/limão rosa"),
    ("Limão Taiti", "limão tahiti"),
    ("Mirtilo (Blueberry)", "blueberry"),
    ("Abóbora Cabotiá", "cabotiá/abóbora japonesa"),
    ("Aipim / Mandioca", "aipim/mandioca/macaxeira"),
    ("Batata Baroa / Mandioquinha", "batata baroa/mandioquinha"),
    ("Batata Inglesa / Monalisa", "batata inglesa"),
    ("Cogumelo Shiitake", "shiitake"),
    ("Cogumelo Shimeji", "shimeji"),
    ("Couve-Manteiga", "couve"),
    ("Escarola / Chicória", "escarola/chicória"),
    ("Milho Verde (Espiga)", "espiga de milho/milho na espiga"),
    ("Pimenta Dedo-de-Moça", "dedo-de-moça"),
    ("Salsão / Aipo", "salsão/aipo"),
    ("Salsa / Salsinha", "salsa/salsinha"),
    ("Carne Seca / Charque", "carne seca/charque"),
    ("Costela Bovina (Janela / Minga)", "costela"),
    ("Fígado Bovino", "fígado"),
    ("Fraldinha / Vazio", "fraldinha/vazio"),
    ("Barriga Suína / Pancetta", "barriga suína/pancetta"),
    ("Toucinho / Torresmo", "toucinho/torresmo"),
    ("Mexilhão / Marisco", "mexilhão/marisco"),
    ("Bacon em Manta / Pedaço", "bacon em pedaço"),
    ("Linguiça Calabresa Defumada", "calabresa"),
    ("Linguiça Paio", "paio"),
    ("Queijo Gorgonzola", "gorgonzola"),
    ("Queijo Mussarela", "mussarela/muçarela/queijo muçarela"),
    ("Queijo Parmesão (Pedaço)", "parmesão"),
    ("Queijo Provolone", "provolone"),
    ("Queijo Ricota", "ricota"),
    ("Bebida Láctea / Achocolatado Pronto", "bebida láctea/achocolatado pronto/toddynho"),
    ("Leite Fermentado (Yakult/Similar)", "yakult"),
    ("Petit Suisse (Danoninho)", "danoninho"),
    ("Esfiha", "esfirra"),
    ("Pão de Cachorro-Quente", "pão de hot dog"),
    ("Pão Francês / Cacetinho", "pão francês/cacetinho/pãozinho/pão de sal"),
    ("Pão Sírio / Pita", "pão sírio/pão pita"),
    ("Rap10 / Tortilha de Trigo", "rap10/tortilha/tortilha de trigo"),
    ("Torta Doce / Salgada", "torta doce/torta salgada"),
    ("Amido de Milho (Maizena)", "maisena/maizena"),
    ("Arroz Agulhinha / Branco", "arroz agulhinha/arroz branco"),
    ("Canjica Branca / Amarela", "canjica branca/canjica amarela"),
    ("Farinha de Milho (Flocão/Cuscuz)", "flocão/cuscuz"),
    ("Fermento Químico em Pó (Bolo)", "fermento em pó/pó royal"),
    ("Linhaça Dourada / Marrom", "linhaça dourada/linhaça marrom"),
    ("Mistura para Bolo", "massa de bolo/massa para bolo"),
    ("Proteína de Soja (PTS)", "carne de soja"),
    ("Macarrão Espaguete", "espaguete"),
    ("Macarrão Farfalle (Gravatinha)", "macarrão gravatinha"),
    ("Macarrão Fettuccine / Talharim", "fettuccine/talharim/macarrão talharim"),
    ("Macarrão Fusilli (Parafuso)", "macarrão parafuso"),
    ("Macarrão Instantâneo (Miojo)", "miojo/lámen"),
    ("Macarrão Padre Nosso / Ave Maria", "macarrão padre nosso/macarrão ave maria"),
    ("Macarrão Penne", "penne"),
    ("Atum em Lata (Óleo / Água)", "atum"),
    ("Azeitona Verde sem Caroço / Fatiada", "azeitona verde sem caroço/azeitona fatiada"),
    ("Cogumelo Champignon em Conserva", "champignon"),
    ("Ervilha em Conserva", "ervilha/ervilha em lata"),
    ("Milho Verde em Conserva", "milho/milho em conserva/milho em lata"),
    ("Palmito em Conserva (Inteiro/Picado)", "palmito"),
    ("Pepino em Conserva (Picles)", "picles"),
    ("Sardinha em Lata (Óleo / Tomate)", "sardinha"),
    ("Óleo de Soja", "óleo de cozinha"),
    ("Açafrão / Cúrcuma", "açafrão/cúrcuma"),
    ("Alho em Pó / Granulado", "alho em pó/alho granulado"),
    ("Colorau / Urucum", "colorau/urucum/colorífico"),
    ("Essência de Baunilha", "baunilha"),
    ("Ketchup", "catchup"),
    ("Molho Barbecue", "barbecue"),
    ("Molho Shoyu", "shoyu/molho de soja"),
    ("Orégano Desidratado", "orégano"),
    ("Pimenta-do-Reino Moída", "pimenta-do-reino"),
    ("Tempero Completo / Pasta de Alho", "tempero completo/tempero pronto/pasta de alho"),
    ("Tempero em Sachê (Sazón/Similar)", "sazón"),
    ("Achocolatado em Pó (Nescau/Toddy)", "achocolatado/nescau/toddy"),
    ("Café Solúvel", "nescafé"),
    ("Café Torrado e Moído", "pó de café/café em pó/café moído"),
    ("Cereal Matinal (Sucrilhos/Corn Flakes)", "sucrilhos"),
    ("Creme de Avelã (Nutella)", "nutella"),
    ("Erva-Mate (Chimarrão)", "chimarrão/erva de chimarrão"),
    ("Filtro de Papel para Café (102/103)", "filtro de café/coador de café"),
    ("Bala / Drops", "bala/drops"),
    ("Biscoito Água e Sal / Cream Cracker", "biscoito água e sal/bolacha água e sal/cream cracker"),
    ("Biscoito de Maizena", "biscoito de maisena/bolacha de maisena"),
    ("Biscoito Maria", "bolacha maria"),
    ("Biscoito Recheado", "bolacha recheada"),
    ("Chocolate Amargo / Meio Amargo", "chocolate amargo/chocolate meio amargo"),
    ("Pipoca de Micro-ondas", "pipoca de microondas"),
    ("Salgadinho Batata Chips (Ruffles/Pringles)", "batata chips/ruffles/pringles"),
    ("Salgadinho de Milho (Doritos/Cheetos)", "doritos/cheetos"),
    ("Batata Palito Congelada", "batata congelada/batata frita congelada"),
    ("Batata Smile / Noisette", "batata smile/batata noisette"),
    ("Empanado de Frango / Nuggets", "empanado de frango/nuggets"),
    ("Água Mineral sem Gás (Garrafa/Galão)", "água mineral/água sem gás/galão de água"),
    ("Bebida Vegetal (Amêndoas/Aveia/Soja)", "leite vegetal/leite de soja/leite de aveia/leite de amêndoas"),
    ("Chá Gelado (Ice Tea)", "ice tea"),
    ("Energético", "red bull"),
    ("Isotônico (Gatorade/Powerade)", "gatorade/powerade"),
    ("Refrigerante Cola", "coca-cola/coca/pepsi"),
    ("Refrigerante Cola Zero", "coca zero/coca-cola zero"),
    ("Refrigerante Guaraná", "guaraná"),
    ("Refrigerante Laranja", "fanta/fanta laranja"),
    ("Refrigerante Limão", "sprite/soda"),
    ("Suco em Pó", "suco de saquinho"),
    ("Cachaça", "pinga"),
    ("Cerveja Lata / Long Neck", "cerveja em lata/cerveja long neck"),
    ("Espumante / Prosecco", "espumante/prosecco"),
    ("Whisky", "uísque"),
    ("Acetona / Removedor de Esmalte", "acetona/removedor de esmalte"),
    ("Aparelho de Barbear / Lâminas", "aparelho de barbear/lâmina de barbear/gilete/gillette"),
    ("Cotonete (Haste Flexível)", "haste flexível"),
    ("Creme de Barbear / Espuma", "creme de barbear/espuma de barbear"),
    ("Creme Dental / Pasta de Dente", "creme dental/pasta de dente"),
    ("Creme Hidratante Corporal", "hidratante"),
    ("Curativo Adesivo (Band-Aid)", "band-aid"),
    ("Desodorante Roll-On / Creme", "desodorante roll-on/desodorante creme"),
    ("Gel / Pomada para Cabelo", "gel para cabelo/gel de cabelo/pomada para cabelo"),
    ("Preservativo", "camisinha"),
    ("Protetor Solar", "filtro solar"),
    ("Shampoo", "xampu"),
    ("Água Sanitária", "cândida/q-boa/qboa"),
    ("Álcool 70% Líquido", "álcool 70/álcool líquido"),
    ("Desodorizador de Ambiente (Aerossol)", "bom ar"),
    ("Esponja de Aço (Bombril)", "bombril/palha de aço"),
    ("Esponja Dupla Face", "esponja de louça/esponja de pia/bucha"),
    ("Limpador Multiuso (Veja/Similar)", "multiuso"),
    ("Luva de Borracha / Limpeza", "luva de borracha/luva de limpeza"),
    ("Odorizador Sanitário (Pedra/Gel)", "pedra sanitária"),
    ("Pano Multiuso (Perfex)", "perfex"),
    ("Prendedor de Roupas", "pregador/pregador de roupa"),
    ("Sabão em Barra (Coco/Glicerina)", "sabão de coco/sabão em pedra"),
    ("Saponáceo Cremoso (Cif)", "cif"),
    ("Tira Manchas (Vanish)", "vanish"),
    ("Acendedor / Isqueiro", "acendedor/isqueiro"),
    ("Pilha AA / AAA", "pilha aa/pilha aaa/pilha palito"),
    ("Plástico Filme (PVC)", "papel filme/filme plástico"),
    ("Saco para Freezer / Congelar", "saco para freezer/saco para congelar"),
    ("Saco Zip Lock", "zip lock/ziploc"),
    ("Creme Preventivo de Assaduras", "pomada de assadura/pomada para assadura/hipoglós"),
    ("Lenço Umedecido Infantil", "lenço umedecido de bebê"),
    ("Areia Higiênica para Gatos", "areia de gato/areia para gato"),
    ("Biscoito / Petisco para Cães", "petisco para cães/petisco para cachorro/biscoito para cachorro"),
    ("Ração Seca para Cães (Adulto/Filhote)", "ração para cães/ração de cachorro/ração para cachorro"),
    ("Ração Seca para Gatos (Adulto/Filhote/Castrado)", "ração para gatos/ração de gato"),
    ("Sachê / Ração Úmida para Cães", "ração úmida para cães/sachê para cães/sachê para cachorro"),
    ("Sachê / Ração Úmida para Gatos", "ração úmida para gatos/sachê para gatos"),
];

pub struct Produto {
    pub nome: &'static str,
    /// O menu em que ele aparece, que também é a seção dele na lista de compras.
    pub menu: &'static str,
    pub apelidos: Vec<&'static str>,
}

impl Produto {
    /// O nome sem o que vem entre parênteses, que ninguém fala.
    pub fn nome_falado(&self) -> &'static str {
        self.nome.split(" (").next().unwrap_or(self.nome)
    }
}

pub static PRODUTOS: LazyLock<Vec<Produto>> = LazyLock::new(|| {
    let mut menu = OUTROS;
    let mut lista = vec![];
    for linha in include_str!("produtos.md").lines() {
        if let Some(titulo) = linha.strip_prefix("## ") {
            let titulo = titulo.rsplit(" - ").next().unwrap_or(titulo).trim();
            menu = MENUS.iter().find(|(t, _)| *t == titulo).map_or(titulo, |(_, curto)| curto);
        } else if let Some((nome, _)) = linha.strip_prefix("| ").and_then(|l| l.split_once(" | "))
            && nome != "Nome"
            && nome != "---"
        {
            let apelidos = APELIDOS.iter().filter(|(n, _)| *n == nome).flat_map(|(_, a)| a.split('/')).collect();
            lista.push(Produto { nome, menu, apelidos });
        }
    }
    lista
});

/// Os menus, na ordem do arquivo.
pub fn menus() -> impl Iterator<Item = &'static str> {
    PRODUTOS.chunk_by(|a, b| a.menu == b.menu).map(|grupo| grupo[0].menu)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::chave;
    use std::collections::HashMap;

    #[test]
    fn todos_os_produtos_do_arquivo_estao_nos_menus() {
        assert_eq!((PRODUTOS.len(), menus().count()), (705, 25));
        assert!(PRODUTOS.iter().all(|p| !p.nome.is_empty() && p.menu != OUTROS));
        assert!(menus().all(|m| m.chars().count() <= 22), "menu com nome comprido demais para a tela");
    }

    /// Trocar o arquivo pode deixar para trás um título, um nome ou um apelido repetido.
    #[test]
    fn nomes_curtos_e_apelidos_combinam_com_o_arquivo() {
        for curto in MENUS.iter().map(|(_, c)| c).chain(GERAIS.iter().map(|(m, _)| m)) {
            assert!(menus().any(|m| m == *curto), "menu que não existe: {curto}");
        }
        for (nome, _) in APELIDOS {
            assert!(PRODUTOS.iter().any(|p| p.nome == *nome), "produto que não existe: {nome}");
        }
        let mut donos = HashMap::new();
        for p in PRODUTOS.iter() {
            assert_eq!(donos.insert(chave(p.nome), p.nome), None, "repetido: {}", p.nome);
        }
        for p in PRODUTOS.iter() {
            for apelido in &p.apelidos {
                let antes = donos.insert(chave(apelido), p.nome);
                assert!(antes.is_none(), "\"{apelido}\" é de {antes:?} e de {}", p.nome);
            }
        }
    }
}
