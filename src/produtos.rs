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

pub const OUTROS: &str = "Outros";

pub struct Produto {
    pub nome: &'static str,
    pub cat: &'static str,
    pub apelidos: Vec<&'static str>,
}

pub fn produtos() -> impl Iterator<Item = Produto> {
    CATALOGO.iter().flat_map(|(cat, textos)| {
        textos.iter().map(|texto| {
            let mut nomes = texto.split('/');
            Produto { nome: nomes.next().unwrap_or_default(), cat, apelidos: nomes.collect() }
        })
    })
}
