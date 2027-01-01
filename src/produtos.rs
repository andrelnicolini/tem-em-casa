/// Os mais comuns, mostrados no primeiro uso. A ordem é a das seções nas telas.
/// Cada texto é "Nome/apelido/apelido". Os apelidos servem para a frase falada e a busca.
pub const CATALOGO: &[(&str, &[&str])] = &[
    (
        "Mercearia",
        &[
            "Arroz", "Feijão", "Macarrão", "Macarrão instantâneo/miojo", "Açúcar", "Sal", "Café/pó de café",
            "Óleo/óleo de soja", "Azeite", "Vinagre", "Farinha de trigo", "Farinha de mandioca", "Farofa", "Fubá",
            "Amido de milho/maisena", "Aveia", "Fermento", "Molho de tomate/extrato de tomate",
            "Milho em conserva/milho", "Ervilha", "Sardinha", "Atum", "Maionese", "Ketchup", "Mostarda",
            "Tempero pronto/caldo", "Leite condensado", "Creme de leite", "Leite em pó",
            "Achocolatado/nescau/toddy", "Chá", "Biscoito/bolacha", "Pão francês/pão/pãozinho", "Pão de forma",
            "Pipoca/milho de pipoca", "Gelatina", "Suco", "Refrigerante", "Água mineral/água",
        ],
    ),
    (
        "Geladeira e carnes",
        &[
            "Leite", "Leite sem lactose", "Ovos", "Manteiga", "Margarina", "Queijo", "Requeijão", "Presunto",
            "Iogurte/danone", "Carne moída", "Carne", "Frango", "Linguiça", "Salsicha", "Peixe", "Pão de queijo",
        ],
    ),
    (
        "Frutas e verduras",
        &[
            "Banana", "Maçã", "Laranja", "Mamão", "Limão", "Tomate", "Cebola", "Alho", "Batata", "Cenoura",
            "Alface", "Cheiro-verde/cheiro verde",
        ],
    ),
    (
        "Limpeza",
        &[
            "Detergente", "Sabão em pó", "Sabão líquido", "Sabão em barra", "Amaciante",
            "Água sanitária/cândida/qboa/kiboa", "Desinfetante/pinho sol", "Álcool",
            "Limpador multiuso/multiuso/veja", "Lustra-móveis/lustra móveis", "Esponja/bucha",
            "Palha de aço/bombril/lã de aço", "Saco de lixo", "Papel toalha", "Guardanapo", "Papel alumínio",
            "Filme plástico", "Fósforo", "Inseticida",
        ],
    ),
    (
        "Higiene",
        &[
            "Papel higiênico", "Sabonete", "Xampu/shampoo", "Condicionador", "Creme dental/pasta de dente",
            "Escova de dente", "Fio dental", "Desodorante", "Absorvente", "Algodão", "Hastes flexíveis/cotonete",
            "Aparelho de barbear/gilete",
        ],
    ),
    ("Bebê", &["Fralda", "Lenço umedecido", "Pomada para assadura", "Fórmula infantil"]),
    ("Pets", &["Ração de cachorro", "Ração de gato", "Areia de gato"]),
    (OUTROS, &[]),
];

/// Os outros 500, tirados das seções de atacados. Só aparecem na busca e na frase, para o primeiro uso continuar curto.
const MAIS: &[(&str, &[&str])] = &[
    (
        "Mercearia",
        &[
            "Arroz integral", "Arroz parboilizado", "Arroz arbóreo/arroz para risoto", "Feijão preto",
            "Feijão branco", "Feijão fradinho", "Feijão de corda", "Lentilha", "Grão-de-bico/grão de bico",
            "Canjica", "Canjiquinha/quirera/xerém", "Trigo para quibe/trigo para kibe",
            "Proteína de soja/carne de soja", "Quinoa", "Chia", "Linhaça", "Gergelim",
            "Pipoca de micro-ondas/pipoca de microondas", "Farinha de trigo integral", "Farinha de milho",
            "Farinha de rosca", "Farinha de arroz", "Farinha de aveia", "Farinha láctea",
            "Flocão de milho/flocão/cuscuz", "Polvilho doce", "Polvilho azedo", "Tapioca/goma de tapioca", "Sagu",
            "Purê de batata instantâneo/purê instantâneo", "Macarrão espaguete/espaguete", "Macarrão parafuso",
            "Macarrão integral", "Macarrão para sopa", "Macarrão de arroz/bifum",
            "Massa para lasanha/massa de lasanha", "Molho branco", "Molho shoyu/shoyu", "Molho inglês",
            "Molho de pimenta", "Molho barbecue/barbecue", "Molho pesto/pesto", "Molho para salada", "Tomate pelado",
            "Passata de tomate/passata", "Vinagre balsâmico/aceto balsâmico", "Vinagre de maçã", "Óleo de milho",
            "Óleo de girassol", "Óleo de canola", "Óleo de coco", "Azeite de dendê/óleo de dendê/dendê",
            "Açúcar mascavo", "Açúcar demerara", "Açúcar de confeiteiro", "Adoçante", "Mel", "Rapadura",
            "Sal grosso", "Sal rosa/sal do himalaia", "Pimenta-do-reino/pimenta do reino/pimenta", "Orégano",
            "Cominho", "Colorau/colorífico", "Açafrão/cúrcuma", "Páprica doce", "Páprica defumada", "Curry",
            "Canela em pó/canela", "Canela em pau/canela em casca", "Cravo-da-índia/cravo da índia/cravo",
            "Noz-moscada/noz moscada", "Louro/folha de louro", "Erva-doce/erva doce", "Chimichurri",
            "Tempero baiano", "Tempero para churrasco", "Alho em pó", "Cebola em pó", "Pimenta calabresa",
            "Caldo de galinha", "Caldo de carne", "Caldo de legumes", "Amaciante de carne",
            "Bicarbonato de sódio/bicarbonato", "Azeitona verde/azeitona", "Azeitona preta", "Palmito",
            "Champignon em conserva/champignon", "Pepino em conserva/picles", "Seleta de legumes", "Alcaparra",
            "Tomate seco", "Ovo de codorna em conserva", "Leite de coco", "Coco ralado", "Doce de leite", "Goiabada",
            "Doce de abóbora", "Geleia", "Pêssego em calda", "Cereja em calda", "Creme de avelã/nutella",
            "Pasta de amendoim", "Paçoca", "Pé de moleque", "Cocada",
            "Chocolate em barra/barra de chocolate/chocolate", "Chocolate branco", "Bombom", "Chocolate em pó",
            "Cacau em pó", "Chocolate granulado/granulado", "Cobertura de chocolate", "Gotas de chocolate", "Bala",
            "Bala de goma/jujuba", "Pirulito", "Chiclete/goma de mascar", "Marshmallow",
            "Essência de baunilha/baunilha", "Mistura para bolo", "Pó para pudim/pudim em pó",
            "Pó para mousse/mousse em pó", "Gelatina sem sabor", "Chantilly", "Cobertura para sorvete",
            "Fermento biológico", "Biscoito de água e sal/bolacha de água e sal",
            "Biscoito cream cracker/cream cracker", "Biscoito recheado/bolacha recheada",
            "Biscoito de maisena/bolacha de maisena", "Biscoito wafer/wafer", "Biscoito de polvilho",
            "Biscoito integral", "Cookies", "Rosquinha", "Torrada", "Salgadinho", "Batata chips", "Batata palha",
            "Amendoim torrado/amendoim", "Amendoim japonês", "Barra de cereal", "Cereal matinal/sucrilhos",
            "Granola", "Castanha de caju", "Castanha-do-pará/castanha do pará", "Nozes", "Amêndoas",
            "Uva-passa/uva passa", "Ameixa seca", "Damasco seco", "Tâmara", "Mix de castanhas", "Pão integral",
            "Pão de hambúrguer", "Pão de cachorro-quente/pão de cachorro quente/pão de hot dog", "Bisnaguinha",
            "Pão sírio/pão árabe", "Bolo pronto/bolo", "Panetone", "Chocotone", "Tortilha/wrap", "Água com gás",
            "Água de coco", "Água tônica", "Refrigerante de cola/coca-cola/coca cola/coca",
            "Refrigerante de guaraná/guaraná", "Refrigerante de laranja", "Refrigerante de limão",
            "Refrigerante sem açúcar/refrigerante zero", "Suco de laranja", "Suco de uva",
            "Suco em pó/refresco em pó/tang", "Chá gelado/chá pronto", "Chá-mate/chá mate", "Chá de camomila",
            "Chá de erva-doce/chá de erva doce", "Chá de hortelã", "Chá de boldo",
            "Chá de capim-cidreira/chá de cidreira/chá de capim cidreira", "Chá verde", "Erva-mate/erva mate",
            "Energético", "Isotônico", "Groselha/xarope de groselha", "Café solúvel", "Café em grãos",
            "Café em cápsula/cápsula de café", "Cappuccino", "Filtro de café/filtro de papel/coador de papel",
            "Cerveja", "Cerveja sem álcool", "Vinho tinto/vinho", "Vinho branco", "Espumante", "Cachaça",
            "Vodca/vodka", "Gim/gin", "Uísque/whisky", "Bebida de soja/leite de soja", "Leite de amêndoas",
            "Sopa instantânea/sopa em pó", "Whey protein/whey",
        ],
    ),
    (
        "Geladeira e carnes",
        &[
            "Leite integral", "Leite desnatado", "Leite semidesnatado", "Leite fermentado/yakult", "Bebida láctea",
            "Iogurte natural", "Iogurte grego", "Creme de leite fresco", "Sobremesa láctea/danette",
            "Queijo muçarela/muçarela/mussarela/queijo mussarela", "Queijo prato",
            "Queijo minas/queijo branco/queijo frescal", "Queijo coalho", "Queijo parmesão/parmesão",
            "Queijo ralado", "Queijo provolone/provolone", "Queijo gorgonzola/gorgonzola", "Queijo cheddar/cheddar",
            "Ricota", "Cream cheese", "Manteiga sem sal", "Manteiga de garrafa", "Mortadela", "Salame",
            "Peito de peru", "Apresuntado", "Patê", "Bacon", "Linguiça calabresa/calabresa", "Linguiça toscana",
            "Paio", "Carne seca/charque/jabá", "Carne de sol", "Bife", "Alcatra", "Contrafilé/contra filé",
            "Picanha", "Filé-mignon/filé mignon", "Patinho", "Coxão mole", "Coxão duro", "Acém", "Músculo",
            "Maminha", "Fraldinha", "Costela bovina/costela", "Fígado", "Rabada", "Dobradinha",
            "Carne de porco/carne suína", "Bisteca/bisteca suína", "Lombo suíno/lombo", "Pernil",
            "Costelinha de porco/costelinha", "Pertences para feijoada", "Peito de frango", "Filé de frango",
            "Coxa de frango", "Sobrecoxa de frango/sobrecoxa", "Asa de frango/asinha", "Frango inteiro",
            "Frango a passarinho", "Coração de frango", "Moela", "Pé de frango", "Peru", "Tilápia/filé de tilápia",
            "Salmão", "Merluza", "Pescada", "Bacalhau", "Camarão", "Hambúrguer", "Hambúrguer de frango",
            "Nuggets/empanado de frango", "Almôndega", "Quibe/kibe", "Lasanha", "Pizza",
            "Batata congelada/batata frita congelada", "Legumes congelados", "Brócolis congelado",
            "Ervilha congelada", "Açaí", "Sorvete", "Picolé", "Polpa de fruta", "Torta salgada/empadão",
            "Comida congelada/prato pronto", "Coxinha", "Salgado congelado/salgadinho de festa", "Pão de alho",
            "Massa de pastel/massa para pastel", "Massa de pizza/massa para pizza", "Nhoque", "Ravióli", "Tofu",
            "Ovos de codorna",
        ],
    ),
    (
        "Frutas e verduras",
        &[
            "Abacate", "Abacaxi", "Acerola", "Ameixa", "Banana-da-terra/banana da terra", "Banana nanica",
            "Banana prata", "Caju", "Caqui", "Coco/coco seco", "Figo", "Goiaba", "Jabuticaba", "Kiwi",
            "Limão-siciliano/limão siciliano", "Maçã verde", "Manga", "Maracujá", "Melancia", "Melão",
            "Mexerica/tangerina/bergamota/ponkan", "Mirtilo/blueberry", "Morango", "Pera", "Pêssego", "Uva",
            "Abóbora", "Abobrinha", "Batata-doce/batata doce", "Mandioquinha/batata-baroa/batata baroa", "Berinjela",
            "Beterraba", "Cará", "Inhame", "Chuchu", "Mandioca/aipim/macaxeira", "Milho verde/espiga de milho",
            "Pepino", "Pimentão/pimentão verde", "Pimentão vermelho", "Pimentão amarelo", "Quiabo", "Rabanete",
            "Jiló", "Maxixe", "Vagem", "Tomate cereja", "Cebola roxa", "Alho-poró/alho poró", "Gengibre",
            "Pimenta dedo-de-moça/pimenta dedo de moça", "Cogumelo fresco/cogumelo/shimeji", "Acelga", "Agrião",
            "Alface americana", "Almeirão", "Brócolis", "Escarola/chicória", "Couve/couve manteiga",
            "Couve-flor/couve flor", "Espinafre", "Repolho", "Repolho roxo", "Rúcula", "Salsão/aipo",
            "Salsinha/salsa", "Cebolinha", "Coentro", "Hortelã", "Manjericão", "Alecrim", "Salada pronta",
        ],
    ),
    (
        "Limpeza",
        &[
            "Sabão para lava-louças/detergente para lava-louças/sabão para lava louças", "Sabão de coco",
            "Sabão em pasta", "Alvejante", "Tira-manchas/tira manchas/vanish", "Passa-roupa/passa roupa", "Cloro",
            "Desengordurante", "Limpa-vidros/limpa vidros", "Limpa-pisos/limpa pisos", "Limpa-forno/limpa forno",
            "Tira-limo/tira limo", "Saponáceo/sapólio/cif", "Limpador perfumado",
            "Aromatizador de ambiente/bom ar/desodorizador", "Pedra sanitária/pastilha sanitária",
            "Cera para piso/cera", "Removedor", "Álcool em gel", "Desentupidor líquido/soda cáustica", "Antimofo",
            "Pano de chão", "Pano de prato", "Pano multiuso/perfex", "Flanela", "Escova de limpeza", "Vassoura",
            "Rodo", "Refil de mop/mop", "Luva de borracha/luva de limpeza",
            "Saco para alimentos/saquinho para freezer", "Saco com fecho/ziploc", "Papel-manteiga/papel manteiga",
            "Marmita de alumínio/marmitex", "Copo descartável", "Prato descartável", "Talher descartável", "Canudo",
            "Palito de dente", "Espeto de churrasco/palito de churrasco", "Refil de repelente elétrico",
            "Raticida/veneno de rato", "Isca para barata/mata-barata/mata barata", "Mata-formiga/mata formiga",
        ],
    ),
    (
        "Higiene",
        &[
            "Sabonete líquido", "Sabonete íntimo", "Sabonete facial", "Xampu anticaspa/shampoo anticaspa",
            "Creme para pentear/creme de pentear", "Máscara para cabelo/creme de hidratação",
            "Óleo para cabelo/reparador de pontas", "Gel para cabelo/gel fixador",
            "Tintura de cabelo/tinta de cabelo", "Água oxigenada", "Enxaguante bucal/antisséptico bucal",
            "Desodorante para os pés", "Talco", "Hidratante/creme hidratante", "Creme para as mãos",
            "Protetor solar", "Protetor labial", "Repelente", "Espuma de barbear/creme de barbear",
            "Loção pós-barba/loção pós barba", "Cera para depilação", "Creme depilatório", "Absorvente interno",
            "Protetor diário/absorvente diário", "Fralda geriátrica", "Lenço de papel", "Demaquilante",
            "Água micelar", "Acetona/removedor de esmalte", "Esmalte", "Lixa de unha", "Curativo/band-aid/band aid",
            "Gaze", "Esparadrapo", "Soro fisiológico", "Preservativo/camisinha", "Perfume/colônia",
            "Disco de algodão",
        ],
    ),
    (
        "Bebê",
        &[
            "Sabonete infantil/sabonete de bebê", "Xampu infantil/xampu de bebê/shampoo infantil",
            "Condicionador infantil", "Óleo para bebê", "Colônia infantil", "Hidratante infantil", "Papinha",
            "Cereal infantil/mucilon", "Composto lácteo", "Biscoito infantil",
            "Creme dental infantil/pasta de dente infantil", "Escova de dente infantil", "Protetor solar infantil",
            "Repelente infantil", "Sabão para roupa de bebê", "Chupeta",
        ],
    ),
    (
        "Pets",
        &[
            "Ração de filhote", "Ração úmida para cachorro/sachê para cachorro",
            "Ração úmida para gato/sachê para gato", "Petisco para cachorro/bifinho", "Petisco para gato",
            "Osso para cachorro", "Tapete higiênico", "Saquinho para cocô",
            "Xampu para cachorro/shampoo para cachorro", "Antipulgas", "Vermífugo", "Eliminador de odores",
            "Ração de passarinho/alpiste", "Ração de peixe",
        ],
    ),
    (
        OUTROS,
        &[
            "Pilha", "Bateria", "Lâmpada", "Vela", "Vela de aniversário", "Carvão",
            "Gás de cozinha/botijão de gás/gás", "Gelo", "Isqueiro", "Fita adesiva/durex", "Cola",
            "Refil de filtro de água", "Adubo",
        ],
    ),
];

pub const OUTROS: &str = "Outros";

pub struct Produto {
    pub nome: &'static str,
    pub cat: &'static str,
    pub apelidos: Vec<&'static str>,
}

pub fn produtos() -> impl Iterator<Item = Produto> {
    comuns().chain(ler(MAIS))
}

pub fn comuns() -> impl Iterator<Item = Produto> {
    ler(CATALOGO)
}

fn ler(lista: &'static [(&'static str, &'static [&'static str])]) -> impl Iterator<Item = Produto> {
    lista.iter().flat_map(|(cat, textos)| {
        textos.iter().map(|texto| {
            let mut nomes = texto.split('/');
            Produto { nome: nomes.next().unwrap_or_default(), cat, apelidos: nomes.collect() }
        })
    })
}
