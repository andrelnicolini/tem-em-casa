//! Usa as telas como uma pessoa usaria: acha o botão pelo texto e toca nele.

use i_slint_backend_testing::{AccessibleRole, ElementHandle, init_no_event_loop};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};
use std::path::PathBuf;
use tem_em_casa::{App, Janela, Painel, TipoLinha, montar};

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
        j.window().set_size(LogicalSize::new(390., 4000.));
        j.show().unwrap();
        j
    }
    fn gravado(&self) -> String {
        std::fs::read_to_string(self.0.join("casa.txt")).unwrap_or_default()
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn existe(j: &Janela, rotulo: &str) -> bool {
    ElementHandle::find_by_accessible_label(j, rotulo).next().is_some()
}

fn tocar(j: &Janela, rotulo: &str) {
    // Ignora títulos com o mesmo texto do botão.
    let alvo = ElementHandle::find_by_accessible_label(j, rotulo).find(|e| e.accessible_role() != Some(AccessibleRole::Text));
    alvo.unwrap_or_else(|| panic!("não achei \"{rotulo}\" na tela")).invoke_accessible_default_action();
}

/// Toque de verdade, que leva o cursor para o campo.
fn tocar_no_campo(j: &Janela, dica: &str) {
    let campo = ElementHandle::find_by_accessible_label(j, dica).next().unwrap();
    let (p, t) = (campo.absolute_position(), campo.size());
    let position = slint::LogicalPosition::new(p.x + t.width / 2., p.y + t.height / 2.);
    let button = PointerEventButton::Left;
    j.window().dispatch_event(WindowEvent::PointerPressed { position, button });
    j.window().dispatch_event(WindowEvent::PointerReleased { position, button });
}

fn voltar(j: &Janela) {
    j.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Back.into() });
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(50));
}

fn lista(j: &Janela) -> Vec<(String, bool)> {
    let itens = j.global::<App>().get_comprar();
    itens.iter().filter(|l| l.tipo == TipoLinha::Item).map(|l| (l.nome.to_string(), l.marcado)).collect()
}

fn casa_com(pasta: &Pasta, produtos: &[&str]) -> Janela {
    let j = pasta.abrir();
    for p in produtos {
        tocar(&j, p);
    }
    tocar(&j, &format!("Montar minha casa ({})", produtos.len()));
    j
}

#[test]
fn primeiro_uso_e_estados() {
    init_no_event_loop();
    let pasta = Pasta::nova("primeiro");
    let j = casa_com(&pasta, &["Arroz", "Café", "Leite"]);
    assert!(existe(&j, "Arroz: Tem. Tocar para mudar"));

    tocar(&j, "Arroz: Tem. Tocar para mudar");
    tocar(&j, "Arroz: Acabando. Tocar para mudar");
    assert_eq!(lista(&j), [("Arroz".into(), false)]);
    assert!(pasta.gravado().contains("Arroz | Mercearia | Acabou"));

    // Tocar de novo já corrige: nenhum aviso cobre os próximos produtos.
    assert_eq!(j.global::<App>().get_aviso(), "");
    tocar(&j, "Arroz: Acabou. Tocar para mudar");
    tocar(&j, "Arroz: Tem. Tocar para mudar");

    // Fechar e abrir de novo mantém a casa.
    drop(j);
    assert!(existe(&pasta.abrir(), "Arroz: Acabando. Tocar para mudar"));
}

#[test]
fn comprado_fica_visivel_e_pode_ser_desmarcado() {
    init_no_event_loop();
    let pasta = Pasta::nova("comprar");
    let j = casa_com(&pasta, &["Arroz", "Leite"]);
    tocar(&j, "Leite: Tem. Tocar para mudar");
    tocar(&j, "Comprar (1)");

    tocar(&j, "Leite, acabando");
    assert_eq!(lista(&j), [("Leite".into(), true)]);
    assert!(pasta.gravado().contains("Leite | Geladeira e carnes | Tem"));

    tocar(&j, "Leite");
    assert_eq!(lista(&j), [("Leite".into(), false)]);
    assert!(pasta.gravado().contains("Leite | Geladeira e carnes | Acabando"));

    tocar(&j, "Leite, acabando");
    tocar(&j, "Tirar os comprados");
    assert_eq!(lista(&j), []);

    j.global::<App>().invoke_outro_item("vela".into());
    j.global::<App>().invoke_outro_item("  ".into());
    assert_eq!(lista(&j), [("Vela".into(), false)]);
}

#[test]
fn lista_separada_por_secao_do_mercado() {
    init_no_event_loop();
    let pasta = Pasta::nova("secoes");
    let j = casa_com(&pasta, &["Arroz", "Café", "Alface", "Detergente"]);
    let app = j.global::<App>();
    for (p, toques) in [("Detergente", 2), ("Café", 1), ("Arroz", 2), ("Alface", 2)] {
        (0..toques).for_each(|_| app.invoke_mudar_situacao(p.into()));
    }
    let nomes = || app.get_comprar().iter().map(|l| l.nome.to_string()).collect::<Vec<_>>();
    let esperado = ["Mercearia", "Arroz", "Café", "Frutas e verduras", "Alface", "Limpeza", "Detergente"];
    assert_eq!(nomes(), esperado);

    // O comprado continua no mesmo lugar.
    tocar(&j, "Comprar (4)");
    tocar(&j, "Café, acabando");
    assert_eq!(nomes(), esperado);
    assert_eq!(app.get_faltam(), 3);
}

#[test]
fn frase_so_grava_depois_do_certo() {
    init_no_event_loop();
    let pasta = Pasta::nova("frase");
    let j = casa_com(&pasta, &["Arroz", "Leite"]);
    let app = j.global::<App>();
    tocar(&j, "Falar");

    app.set_frase("".into());
    tocar(&j, "Pronto");
    assert_eq!(app.get_painel(), Painel::Falar);
    assert!(!app.get_frase_erro().is_empty());

    app.set_frase("acabou o arroz e a vela".into());
    tocar(&j, "Pronto");
    assert_eq!(app.get_painel(), Painel::Conferir);
    assert_eq!(lista(&j), []);

    tocar(&j, "Corrigir");
    assert_eq!(app.get_frase(), "acabou o arroz e a vela");
    tocar(&j, "Pronto");
    tocar(&j, "Certo");
    assert_eq!(lista(&j), [("Arroz".into(), false), ("Vela".into(), false)]);
    tocar(&j, "Desfazer");
    assert_eq!(lista(&j), []);
}

/// O aviso de permissão do teclado tira o foco da janela e some junto com o teclado (o Slint o fecha).
#[test]
fn ensina_a_liberar_o_microfone_quando_ele_nao_abre() {
    init_no_event_loop();
    let pasta = Pasta::nova("microfone");
    let j = casa_com(&pasta, &["Arroz"]);
    let ativa = |sim| {
        j.window().dispatch_event(WindowEvent::WindowActiveChanged(sim));
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(50));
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
fn ronda_responde_volta_e_termina() {
    init_no_event_loop();
    let pasta = Pasta::nova("ronda");
    let j = casa_com(&pasta, &["Arroz", "Café"]);
    let app = j.global::<App>();
    tocar(&j, "Conferir a casa");
    assert_eq!((app.get_ronda_nome().as_str(), app.get_ronda_total()), ("Arroz", 2));

    tocar(&j, "Acabou");
    assert_eq!(app.get_ronda_nome(), "Café");
    tocar(&j, "Voltar ao anterior");
    assert_eq!((app.get_ronda_nome().as_str(), app.get_faltam()), ("Arroz", 0));
    tocar(&j, "Acabando");
    tocar(&j, "Tem");
    assert_eq!((app.get_ronda_pos(), app.get_faltam()), (2, 1));
    tocar(&j, "Ver a lista");
    assert_eq!(app.get_painel(), Painel::Nenhum);

    // Quem já conferiu não é perguntado de novo no mesmo dia.
    app.invoke_comecar_ronda();
    assert_eq!(app.get_ronda_total(), 0);
}

#[test]
fn busca_acrescenta_renomeia_e_tira() {
    init_no_event_loop();
    let pasta = Pasta::nova("item");
    let j = casa_com(&pasta, &["Arroz"]);
    let app = j.global::<App>();

    app.set_busca("miojo".into());
    app.invoke_buscar();
    tocar(&j, "+ Pôr em casa: Macarrão instantâneo");
    app.set_busca("vela".into());
    app.invoke_buscar();
    tocar(&j, "+ Pôr em casa: Vela");
    assert!(existe(&j, "Vela: Tem. Tocar para mudar"));
    // O que já está em casa não é oferecido de novo.
    app.set_busca("velas".into());
    app.invoke_buscar();
    assert!(!app.get_casa().iter().any(|l| l.tipo == TipoLinha::Sugestao));
    app.set_busca("".into());
    app.invoke_buscar();

    tocar(&j, "Vela. Mudar nome ou tirar da casa");
    app.set_item_nome("arroz".into());
    tocar(&j, "Salvar");
    assert!(!app.get_item_erro().is_empty());
    app.set_item_nome("Vela | grande".into());
    tocar(&j, "Salvar");
    tocar(&j, "Vela grande. Mudar nome ou tirar da casa");
    tocar(&j, "Tirar da casa");
    tocar(&j, "Desfazer");
    tocar(&j, "Vela grande. Mudar nome ou tirar da casa");
    tocar(&j, "Tirar da casa");
    assert!(!pasta.gravado().contains("Vela"));
}

#[test]
fn catalogo_grande_so_aparece_na_busca() {
    init_no_event_loop();
    let pasta = Pasta::nova("catalogo");
    let j = pasta.abrir();
    let app = j.global::<App>();
    let opcoes: usize = app.get_grupos().iter().map(|g| g.opcoes.row_count()).sum();
    assert!(opcoes <= 130, "primeiro uso com {opcoes} produtos");
    drop(j);

    let j = casa_com(&pasta, &["Arroz"]);
    let app = j.global::<App>();
    let sugestoes = |busca: &str| {
        app.set_busca(busca.into());
        app.invoke_buscar();
        app.get_casa().iter().filter(|l| l.tipo == TipoLinha::Sugestao).map(|l| l.nome.to_string()).collect::<Vec<_>>()
    };
    // O nome procurado vem primeiro, e a lista continua curta.
    for nome in ["Uva", "Coco", "Queijo", "Pera", "Milho verde"] {
        assert_eq!(sugestoes(nome)[0], nome);
    }
    assert!(sugestoes("a").len() <= 9);
    sugestoes("pão de hamb");
    tocar(&j, "+ Pôr em casa: Pão de hambúrguer");
    assert!(pasta.gravado().contains("Pão de hambúrguer | Mercearia | Tem"));
}

#[test]
fn copia_errada_nao_apaga_e_copia_certa_restaura() {
    init_no_event_loop();
    let (a, b) = (Pasta::nova("copia-a"), Pasta::nova("copia-b"));
    let j = casa_com(&a, &["Arroz", "Leite"]);
    let app = j.global::<App>();
    app.invoke_abrir_copia();
    let copia = app.get_copia_texto();
    app.set_copia_colada("qualquer coisa".into());
    tocar(&j, "Restaurar");
    assert!(!app.get_copia_erro().is_empty());
    assert!(a.gravado().contains("Arroz"));

    // Outro aparelho, no primeiro uso.
    let novo = b.abrir();
    tocar(&novo, "Já tenho uma cópia");
    novo.global::<App>().set_copia_colada(copia);
    tocar(&novo, "Restaurar");
    assert!(existe(&novo, "Leite: Tem. Tocar para mudar"));
    assert!(!existe(&novo, "Desfazer"));
}

#[test]
fn copiar_e_colar() {
    init_no_event_loop();
    let pasta = Pasta::nova("teclado");
    let j = casa_com(&pasta, &["Arroz"]);
    let app = j.global::<App>();
    assert!(!existe(&j, "Cópia da casa"));
    tocar(&j, "Sobre");
    tocar(&j, "Cópia da casa");
    tocar(&j, "Copiar minha casa");

    tocar_no_campo(&j, "O texto aparece aqui");
    let ctrl: slint::SharedString = Key::Control.into();
    j.window().dispatch_event(WindowEvent::KeyPressed { text: ctrl.clone() });
    j.window().dispatch_event(WindowEvent::KeyPressed { text: "v".into() });
    j.window().dispatch_event(WindowEvent::KeyReleased { text: "v".into() });
    j.window().dispatch_event(WindowEvent::KeyReleased { text: ctrl });
    assert!(app.get_copia_colada().contains("Arroz | Mercearia | Tem"));

    app.set_copia_colada("".into());
    tocar(&j, "Colar o texto");
    assert!(app.get_copia_colada().contains("Arroz | Mercearia | Tem"));

    voltar(&j);
    assert_eq!(app.get_painel(), Painel::Nenhum);
}

#[test]
fn voltar_fecha_o_painel_mesmo_depois_de_escrever() {
    init_no_event_loop();
    let pasta = Pasta::nova("voltar");
    let j = casa_com(&pasta, &["Arroz"]);
    let app = j.global::<App>();
    let esperar = || i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(50));

    // O campo com o cursor some ao trocar de tela.
    tocar(&j, "Comprar");
    esperar();
    tocar_no_campo(&j, "Outro item");
    tocar(&j, "Casa");
    esperar();
    tocar(&j, "Arroz. Mudar nome ou tirar da casa");
    esperar();
    voltar(&j);
    assert_eq!(app.get_painel(), Painel::Nenhum);

    // O campo da frase some ao passar para a conferência.
    tocar(&j, "Falar");
    esperar();
    app.set_frase("acabou o arroz".into());
    tocar(&j, "Pronto");
    esperar();
    voltar(&j);
    assert_eq!(app.get_painel(), Painel::Nenhum);
}

#[test]
fn dados_danificados_sao_preservados() {
    init_no_event_loop();
    let pasta = Pasta::nova("danificado");
    std::fs::write(pasta.0.join("casa.txt"), b"\xff\xfe lixo").unwrap();
    let j = casa_com(&pasta, &["Arroz"]);
    assert!(pasta.gravado().contains("Arroz"));
    let guardado = std::fs::read_dir(&pasta.0).unwrap().flatten().find(|f| f.file_name().to_string_lossy().contains("danificado"));
    assert_eq!(std::fs::read(guardado.expect("arquivo guardado").path()).unwrap(), b"\xff\xfe lixo");
    drop(j);
}

#[test]
fn avisa_quando_nao_consegue_gravar() {
    init_no_event_loop();
    let pasta = Pasta::nova("sem-gravar");
    let j = pasta.abrir();
    // Uma pasta no lugar do arquivo temporário impede a gravação.
    std::fs::create_dir(pasta.0.join("casa.novo")).unwrap();
    tocar(&j, "Arroz");
    tocar(&j, "Montar minha casa (1)");
    assert!(j.global::<App>().get_aviso().contains("Não consegui guardar"));
}

#[test]
fn nao_abre_por_cima_de_dados_bloqueados() {
    init_no_event_loop();
    let pasta = Pasta::nova("bloqueado");
    std::fs::create_dir(pasta.0.join("casa.txt")).unwrap();
    assert!(montar(&pasta.0).is_err());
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
    let j = casa_com(&pasta, &["Arroz"]);
    assert!(!existe(&j, "Enviar no WhatsApp"));
    j.window().set_size(LogicalSize::new(1000., 440.));
    assert!(existe(&j, "Conferir a casa") && existe(&j, "Enviar no WhatsApp"));
}
