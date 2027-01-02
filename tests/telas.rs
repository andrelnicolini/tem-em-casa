//! Usa as telas como uma pessoa usaria: acha o botão pelo texto e toca nele.

use i_slint_backend_testing::{ElementHandle, ElementQuery, init_no_event_loop, mock_elapsed_time};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tem_em_casa::{App, Janela, Painel, montar};

struct Pasta(PathBuf);

impl Pasta {
    fn nova(nome: &str) -> Self {
        let p = std::env::temp_dir().join(format!("tem-em-casa-teste-{}-{nome}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Pasta(p)
    }
    fn abrir(&self) -> Janela {
        let j = montar(&self.0).unwrap();
        // Bem alta: a busca por botões só enxerga o que não está escondido pela rolagem.
        j.window().set_size(LogicalSize::new(390., 7000.));
        j.show().unwrap();
        j
    }
    fn gravado(&self) -> String {
        std::fs::read_to_string(self.0.join("lista.txt")).unwrap_or_default()
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn achar(j: &Janela, rotulo: &str) -> Option<ElementHandle> {
    ElementQuery::from_root(j).match_descendants().match_accessible_label(rotulo).find_first()
}

fn existe(j: &Janela, rotulo: &str) -> bool {
    achar(j, rotulo).is_some()
}

/// O meio e o rótulo de cada "Comprar ..." na tela, de cima para baixo.
fn a_venda(j: &Janela) -> BTreeSet<(i32, String)> {
    let comprar = |e: &ElementHandle| e.accessible_label().is_some_and(|r| r.starts_with("Comprar "));
    let achados = ElementQuery::from_root(j).match_descendants().match_predicate(comprar).find_all();
    let meio = |e: &ElementHandle| (e.absolute_position().y + e.size().height / 2.) as i32;
    achados.iter().map(|e| (meio(e), e.accessible_label().unwrap().into())).collect()
}

fn esperar() {
    mock_elapsed_time(Duration::from_millis(50));
}

fn tocar(j: &Janela, rotulo: &str) {
    achar(j, rotulo).unwrap_or_else(|| panic!("não achei \"{rotulo}\" na tela")).invoke_accessible_default_action();
    esperar();
}

/// Toque de verdade, na posição do elemento: leva o cursor para o campo e respeita o que está por cima.
fn tocar_com_o_dedo(j: &Janela, rotulo: &str) {
    let alvo = achar(j, rotulo).unwrap_or_else(|| panic!("não achei \"{rotulo}\" na tela"));
    let (p, t) = (alvo.absolute_position(), alvo.size());
    let position = LogicalPosition::new(p.x + t.width / 2., p.y + t.height / 2.);
    let button = PointerEventButton::Left;
    j.window().dispatch_event(WindowEvent::PointerPressed { position, button });
    // A lista espera um pouco para saber se é toque ou rolagem.
    mock_elapsed_time(Duration::from_millis(200));
    j.window().dispatch_event(WindowEvent::PointerReleased { position, button });
    esperar();
}

fn rolar(j: &Janela, y: f32) {
    let position = LogicalPosition::new(180., 400.);
    j.window().dispatch_event(WindowEvent::PointerScrolled { position, delta_x: 0., delta_y: y });
    (0..40).for_each(|_| esperar());
}

fn voltar(j: &Janela) {
    j.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Back.into() });
    esperar();
}

fn buscar(j: &Janela, texto: &str) -> Vec<String> {
    let app = j.global::<App>();
    app.set_busca(texto.into());
    app.invoke_buscar();
    app.get_produtos().iter().map(|p| p.nome.to_string()).collect()
}

/// A lista de compras como aparece na tela: "# Frutas", "2 Abacate" e, se comprado, "+2 Abacate".
fn lista(j: &Janela) -> Vec<String> {
    let linha = |l: tem_em_casa::Linha| match (l.titulo, l.comprado) {
        (true, _) => format!("# {}", l.nome),
        (_, true) => format!("+{} {}", l.quantidade, l.nome),
        _ => format!("{} {}", l.quantidade, l.nome),
    };
    j.global::<App>().get_lista().iter().map(linha).collect()
}

/// Abre o app com estes produtos já na lista.
fn com_lista(pasta: &Pasta, itens: &[&str]) -> Janela {
    let j = pasta.abrir();
    for item in itens {
        j.global::<App>().invoke_outro_item((*item).into());
    }
    j
}

#[test]
fn menu_abre_mostra_os_produtos_e_fecha() {
    init_no_event_loop();
    let pasta = Pasta::nova("menus");
    let j = pasta.abrir();
    let app = j.global::<App>();
    assert_eq!(app.get_menus().row_count(), 25);
    assert!(app.get_menus().iter().all(|m| existe(&j, &m)));
    assert!(!existe(&j, "Comprar Abacate"));

    // Vigiar a altura de cada linha já fez este menu levar segundos para abrir. O normal é perto de 0,1 s.
    let inicio = Instant::now();
    tocar(&j, "Frutas");
    assert!(inicio.elapsed() < Duration::from_secs(2));
    assert_eq!(app.get_produtos().row_count(), 56);
    assert_eq!(a_venda(&j).len(), 56);
    assert_eq!(achar(&j, "Frutas").unwrap().accessible_expanded(), Some(true));

    // Abrir outro fecha o primeiro; tocar de novo fecha.
    tocar(&j, "Aves");
    assert!(!existe(&j, "Comprar Abacate") && existe(&j, "Comprar Moela de Frango"));
    tocar(&j, "Aves");
    assert!(!existe(&j, "Comprar Moela de Frango"));
    assert_eq!(achar(&j, "Aves").unwrap().accessible_expanded(), Some(false));

    tocar(&j, "Padaria");
    voltar(&j);
    assert_eq!(app.get_menu_aberto(), "");
}

#[test]
fn comprar_com_quantidade_so_entra_na_lista_ao_enviar() {
    init_no_event_loop();
    let pasta = Pasta::nova("comprar");
    let j = pasta.abrir();
    tocar(&j, "Frutas");
    tocar(&j, "Comprar Abacate");
    assert!(existe(&j, "Quantidade: 1"));
    tocar(&j, "Menos");
    assert!(existe(&j, "Quantidade: 1"));
    tocar(&j, "Mais");
    tocar(&j, "Mais");
    tocar(&j, "Menos");
    assert!(existe(&j, "Quantidade: 2"));
    assert!(lista(&j).is_empty() && pasta.gravado().is_empty());

    tocar(&j, "Enviar");
    assert_eq!(lista(&j), ["# Frutas", "2 Abacate"]);
    assert!(pasta.gravado().contains("2 | Comprar | Abacate"));
    assert!(existe(&j, "Lista (1)") && !existe(&j, "Enviar"));

    // Cada produto começa em 1; o que já está na lista, na quantidade dele.
    tocar(&j, "Comprar Banana Prata");
    assert!(existe(&j, "Quantidade: 1"));
    tocar(&j, "Cancelar");
    tocar(&j, "Abacate: 2 na lista. Mudar");
    tocar(&j, "Mais");
    tocar(&j, "Enviar");
    assert_eq!(lista(&j), ["# Frutas", "3 Abacate"]);

    tocar(&j, "Abacate: 3 na lista. Mudar");
    tocar(&j, "Tirar da lista");
    assert!(lista(&j).is_empty() && existe(&j, "Comprar Abacate"));
    tocar(&j, "Desfazer");
    assert_eq!(lista(&j), ["# Frutas", "3 Abacate"]);

    // Fechar e abrir de novo mantém a lista.
    drop(j);
    assert_eq!(lista(&pasta.abrir()), ["# Frutas", "3 Abacate"]);
}

/// Em uma tela de celular, com toques de verdade.
#[test]
fn quantidade_e_tarja_ficam_a_vista() {
    init_no_event_loop();
    let pasta = Pasta::nova("rolagem");
    let j = pasta.abrir();
    let app = j.global::<App>();
    j.window().set_size(LogicalSize::new(360., 700.));
    let y = |rotulo: &str| achar(&j, rotulo).unwrap_or_else(|| panic!("{rotulo} fora da tela")).absolute_position().y;
    let topo = y("Frutas");
    let barra = y("Lista");

    // O menu tocado vai para o topo, mesmo com outro aberto acima dele.
    tocar_com_o_dedo(&j, "Frutas");
    rolar(&j, -9000.);
    assert!(existe(&j, "Pet Shop"));
    tocar_com_o_dedo(&j, "Limpeza");
    assert_eq!(y("Limpeza"), topo);

    // A tarja fica no topo enquanto os produtos dela passam, e os de baixo a empurram.
    rolar(&j, -900.);
    assert_eq!(y("Limpeza"), topo);
    assert!(!existe(&j, "Utilidades Domésticas"));

    // O último produto à vista abre a quantidade sem sair da tela.
    let (_, baixo) = a_venda(&j).into_iter().rfind(|(meio, _)| (*meio as f32) < barra - 8.).unwrap();
    tocar_com_o_dedo(&j, &baixo);
    let enviar = achar(&j, "Enviar").expect("quantidade fora da tela");
    assert!(enviar.absolute_position().y + enviar.size().height <= barra - 8.);
    tocar_com_o_dedo(&j, "Mais");
    tocar_com_o_dedo(&j, "Enviar");
    assert_eq!(lista(&j), ["# Limpeza".to_string(), format!("2 {}", baixo.trim_start_matches("Comprar "))]);

    // Ver a lista e voltar não perde o lugar; tocar na tarja fecha o menu.
    let antes = app.get_rolagem();
    tocar_com_o_dedo(&j, "Lista (1)");
    tocar_com_o_dedo(&j, "Produtos");
    assert_eq!((app.get_rolagem(), y("Limpeza")), (antes, topo));
    tocar_com_o_dedo(&j, "Limpeza");
    assert_eq!(app.get_menu_aberto(), "");
    assert!(existe(&j, "Limpeza") && existe(&j, "Pet Shop"));
}

#[test]
fn comprado_vai_para_o_fim_marcado() {
    init_no_event_loop();
    let pasta = Pasta::nova("comprado");
    let j = com_lista(&pasta, &["2 abacate", "detergente", "3 chuchu", "incenso"]);
    let app = j.global::<App>();
    tocar(&j, "Lista (4)");
    let secoes = ["# Frutas", "2 Abacate", "# Legumes e Verduras", "3 Chuchu", "# Limpeza", "1 Detergente", "# Outros", "1 Incenso"];
    assert_eq!(lista(&j), secoes);

    tocar(&j, "2 x Abacate");
    assert_eq!(achar(&j, "2 x Abacate").unwrap().accessible_checked(), Some(true));
    tocar(&j, "1 x Incenso");
    assert_eq!(lista(&j)[4..], ["# Comprados", "+2 Abacate", "+1 Incenso"]);
    assert!(pasta.gravado().contains("2 | Comprado | Abacate"));
    assert!(existe(&j, "Lista (2)"));

    // Tocar de novo desmarca e devolve para a seção.
    tocar(&j, "1 x Incenso");
    tocar(&j, "2 x Abacate");
    assert_eq!(lista(&j), secoes);

    tocar(&j, "2 x Abacate");
    tocar(&j, "Tirar os comprados");
    assert_eq!((lista(&j).len(), app.get_faltam()), (6, 3));
    tocar(&j, "Desfazer");
    assert_eq!(lista(&j).last().unwrap(), "+2 Abacate");

    // Nos menus, o comprado volta a ser oferecido.
    tocar(&j, "Produtos");
    tocar(&j, "Frutas");
    assert!(existe(&j, "Comprar Abacate"));
}

#[test]
fn outro_item_com_quantidade() {
    init_no_event_loop();
    let pasta = Pasta::nova("outro");
    let j = com_lista(&pasta, &["2 velas", "  ", "3"]);
    assert_eq!(lista(&j), ["# Utilidades Domésticas", "2 Vela"]);
}

#[test]
fn busca_acha_pelo_nome_e_aceita_o_que_nao_existe() {
    init_no_event_loop();
    let pasta = Pasta::nova("busca");
    let j = pasta.abrir();
    let app = j.global::<App>();
    // O nome procurado vem primeiro, e a lista continua curta.
    for (texto, primeiro) in [("uva", "Uva Rubi"), ("coco", "Coco Seco"), ("miojo", "Macarrão Instantâneo (Miojo)"), ("LIMAO", "Limão Taiti")] {
        assert_eq!(buscar(&j, texto)[0], primeiro);
    }
    assert!(buscar(&j, "a").len() <= 31);
    assert!(!existe(&j, "Frutas"));

    buscar(&j, "incenso");
    tocar(&j, "Comprar Incenso");
    tocar(&j, "Mais");
    tocar(&j, "Enviar");
    assert_eq!(lista(&j), ["# Outros", "2 Incenso"]);
    assert_eq!((app.get_busca().as_str(), app.get_aviso().as_str()), ("", "2 x Incenso na lista"));
    assert!(existe(&j, "Frutas"));
    tocar(&j, "Desfazer");
    assert!(lista(&j).is_empty());

    // Só espaços não é busca.
    buscar(&j, "  ");
    assert!(existe(&j, "Frutas"));
}

#[test]
fn frase_so_grava_depois_do_certo() {
    init_no_event_loop();
    let pasta = Pasta::nova("frase");
    let j = com_lista(&pasta, &["2 leite integral"]);
    let app = j.global::<App>();
    tocar(&j, "Falar");

    tocar(&j, "Pronto");
    assert_eq!(app.get_painel(), Painel::Falar);
    assert!(!app.get_frase_erro().is_empty());

    app.set_frase("duas cenouras e um arroz, comprei leite".into());
    tocar(&j, "Pronto");
    assert_eq!(app.get_painel(), Painel::Conferir);
    assert!(existe(&j, "2 x Cenoura") && existe(&j, "Comprado"));
    assert_eq!(lista(&j).len(), 2);

    tocar(&j, "Corrigir");
    assert_eq!(app.get_frase(), "duas cenouras e um arroz, comprei leite");
    tocar(&j, "Pronto");
    tocar(&j, "Certo");
    let leite = "+2 Leite Integral (Caixa/Garrafa)";
    assert_eq!(lista(&j), ["# Legumes e Verduras", "2 Cenoura", "# Grãos e Farinhas", "1 Arroz", "# Comprados", leite]);
    tocar(&j, "Desfazer");
    assert_eq!(lista(&j), ["# Laticínios e Ovos", &leite[1..]]);
}

/// O aviso de permissão do teclado tira o foco da janela e some junto com o teclado (o Slint o fecha).
#[test]
fn ensina_a_liberar_o_microfone_quando_ele_nao_abre() {
    init_no_event_loop();
    let pasta = Pasta::nova("microfone");
    let j = pasta.abrir();
    let ativa = |sim| {
        j.window().dispatch_event(WindowEvent::WindowActiveChanged(sim));
        esperar();
    };
    let ajuda = "O microfone não abriu? Nas Configurações do celular, toque em Apps, Gboard, Permissões, Microfone e permita.";
    ativa(true);
    tocar(&j, "Falar");
    ativa(true);
    assert!(!existe(&j, ajuda));
    ativa(false);
    ativa(true);
    assert!(existe(&j, ajuda));

    // Abrir de novo começa sem a ajuda.
    tocar(&j, "Fechar");
    tocar(&j, "Falar");
    ativa(true);
    assert!(!existe(&j, ajuda));
}

#[test]
fn voltar_funciona_mesmo_depois_de_escrever() {
    init_no_event_loop();
    let pasta = Pasta::nova("voltar");
    let j = pasta.abrir();
    let app = j.global::<App>();

    // O campo com o cursor some ao trocar de tela.
    tocar(&j, "Lista");
    tocar_com_o_dedo(&j, "Outro item");
    tocar(&j, "Produtos");
    tocar(&j, "Sobre");
    voltar(&j);
    assert_eq!(app.get_painel(), Painel::Nenhum);

    // Abrir um menu ou um produto tira o cursor da busca.
    tocar_com_o_dedo(&j, "Buscar um produto");
    tocar(&j, "Frutas");
    voltar(&j);
    assert_eq!(app.get_menu_aberto(), "");

    // O campo da frase some ao passar para a conferência.
    tocar(&j, "Falar");
    app.set_frase("acabou o arroz".into());
    tocar(&j, "Pronto");
    voltar(&j);
    assert_eq!(app.get_painel(), Painel::Nenhum);
}

#[test]
fn versao_antiga_vira_lista_e_fica_guardada() {
    init_no_event_loop();
    let pasta = Pasta::nova("antiga");
    let antiga = "TEM EM CASA | 1 | 5 | 7\nArroz | Mercearia | Acabou | 3\nLeite | Geladeira e carnes | Acabando | 0\nCafé | Mercearia | Tem | 9";
    std::fs::write(pasta.0.join("casa.txt"), antiga).unwrap();
    let j = pasta.abrir();
    assert_eq!(lista(&j), ["# Laticínios e Ovos", "1 Leite", "# Grãos e Farinhas", "1 Arroz"]);
    j.global::<App>().invoke_tirar("Arroz".into());
    drop(j);

    // Depois da primeira mudança vale a lista nova.
    assert_eq!(lista(&pasta.abrir()), ["# Laticínios e Ovos", "1 Leite"]);
    assert_eq!(std::fs::read_to_string(pasta.0.join("casa.txt")).unwrap(), antiga);
}

#[test]
fn dados_danificados_sao_preservados() {
    init_no_event_loop();
    let pasta = Pasta::nova("danificado");
    std::fs::write(pasta.0.join("lista.txt"), b"\xff\xfe lixo").unwrap();
    let j = pasta.abrir();
    assert!(j.global::<App>().get_aviso().contains("Não consegui ler"));
    j.global::<App>().invoke_outro_item("arroz".into());
    assert!(pasta.gravado().contains("Arroz"));
    let guardado = std::fs::read_dir(&pasta.0).unwrap().flatten().find(|f| f.file_name().to_string_lossy().contains("danificado"));
    assert_eq!(std::fs::read(guardado.expect("arquivo guardado").path()).unwrap(), b"\xff\xfe lixo");
}

#[test]
fn avisa_quando_nao_consegue_gravar() {
    init_no_event_loop();
    let pasta = Pasta::nova("sem-gravar");
    let j = pasta.abrir();
    // Uma pasta no lugar do arquivo temporário impede a gravação.
    std::fs::create_dir(pasta.0.join("lista.novo")).unwrap();
    tocar(&j, "Frutas");
    tocar(&j, "Comprar Abacate");
    tocar(&j, "Enviar");
    assert!(j.global::<App>().get_aviso().contains("Não consegui guardar"));
}

#[test]
fn nao_abre_por_cima_de_dados_bloqueados() {
    init_no_event_loop();
    for arquivo in ["lista.txt", "casa.txt"] {
        let pasta = Pasta::nova("bloqueado");
        std::fs::create_dir(pasta.0.join(arquivo)).unwrap();
        assert!(montar(&pasta.0).is_err(), "{arquivo}");
    }
}

#[test]
fn sobre_mostra_versao_e_licenca() {
    init_no_event_loop();
    let pasta = Pasta::nova("sobre");
    let j = pasta.abrir();
    tocar(&j, "Sobre");
    assert_eq!(j.global::<App>().get_painel(), Painel::Sobre);
    assert!(existe(&j, "Ler o guia na internet"));
    assert!(existe(&j, include_str!("../LICENSE").trim()));
}

#[test]
fn duas_colunas_com_o_celular_deitado() {
    init_no_event_loop();
    let pasta = Pasta::nova("larga");
    let j = pasta.abrir();
    assert!(!existe(&j, "Enviar no WhatsApp"));
    j.window().set_size(LogicalSize::new(1000., 440.));
    assert!(existe(&j, "Frutas") && existe(&j, "Enviar no WhatsApp"));
}
