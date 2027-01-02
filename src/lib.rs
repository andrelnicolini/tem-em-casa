mod produtos;
mod regras;

use produtos::{PRODUTOS, Produto, menus};
use regras::{Item, chave, normalizar};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

slint::include_modules!();

const MAX_ACHADOS: usize = 30;

fn linha(nome: &str, quantidade: u32, comprado: bool) -> Linha {
    Linha { nome: nome.into(), titulo: false, quantidade: quantidade as i32, comprado }
}

fn titulo(nome: &str) -> Linha {
    Linha { titulo: true, ..linha(nome, 0, false) }
}

/// Troca só as linhas que mudaram, para a lista não piscar nem perder a rolagem.
fn atualizar(modelo: &VecModel<Linha>, novas: Vec<Linha>) {
    if modelo.row_count() != novas.len() {
        return modelo.set_vec(novas);
    }
    for (i, nova) in novas.into_iter().enumerate() {
        if modelo.row_data(i).as_ref() != Some(&nova) {
            modelo.set_row_data(i, nova);
        }
    }
}

// ---------- Arquivo ----------

/// Grava em um arquivo ao lado e troca, para não perder dados se o aparelho desligar no meio.
fn gravar(arquivo: &Path, texto: &str) -> std::io::Result<()> {
    if let Some(pasta) = arquivo.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    let novo = arquivo.with_extension("novo");
    let mut f = std::fs::File::create(&novo)?;
    f.write_all(texto.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(novo, arquivo)
}

/// None: o arquivo não existe. Some(None): existe, mas não dá para entender.
/// Err: existe, mas não abriu. Seguir adiante gravaria por cima dele.
fn ler(arquivo: &Path) -> std::io::Result<Option<Option<Vec<Item>>>> {
    match std::fs::read(arquivo) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        lido => Ok(Some(String::from_utf8(lido?).ok().and_then(|t| regras::ler_arquivo(&t)))),
    }
}

/// Devolve a lista e se havia dados ilegíveis, que ficam guardados em outro arquivo.
fn carregar(arquivo: &Path) -> std::io::Result<(Vec<Item>, bool)> {
    match ler(arquivo)? {
        Some(Some(itens)) => Ok((itens, false)),
        Some(None) => {
            let agora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
            std::fs::rename(arquivo, arquivo.with_extension(format!("danificado-{agora}")))?;
            Ok((vec![], true))
        }
        // Até a 0.2.3 os dados ficavam em casa.txt, que continua guardado como estava.
        None => Ok((ler(&arquivo.with_file_name("casa.txt"))?.flatten().unwrap_or_default(), false)),
    }
}

// ---------- Ligação entre regras e telas ----------

#[derive(Default)]
struct Dados {
    itens: Vec<Item>,
    /// A lista antes da última mudança, para o "Desfazer".
    anterior: Option<Vec<Item>>,
    entendido: Vec<Item>,
}

struct Controle {
    janela: slint::Weak<Janela>,
    arquivo: PathBuf,
    dados: RefCell<Dados>,
    linhas_produtos: Rc<VecModel<Linha>>,
    linhas_lista: Rc<VecModel<Linha>>,
}

impl Controle {
    fn tela(&self, f: impl FnOnce(App)) {
        if let Some(janela) = self.janela.upgrade() {
            f(janela.global::<App>());
        }
    }

    fn avisar(&self, texto: &str) {
        let pode = self.dados.borrow().anterior.is_some();
        self.tela(|app| {
            app.set_aviso(texto.into());
            app.set_pode_desfazer(pode);
            app.set_aviso_numero(app.get_aviso_numero().wrapping_add(1));
        });
    }

    /// Grava e redesenha. Devolve false, já com o aviso na tela, se não conseguiu gravar.
    fn salvar(&self) -> bool {
        let texto = regras::gerar_arquivo(&self.dados.borrow().itens);
        let gravou = gravar(&self.arquivo, &texto).is_ok();
        self.desenhar();
        if !gravou {
            self.avisar("Não consegui guardar. Veja se há espaço livre no aparelho.");
        }
        gravou
    }

    /// Mudança que pode ser desfeita.
    fn mudar(&self, aviso: &str, f: impl FnOnce(&mut Vec<Item>)) {
        {
            let mut d = self.dados.borrow_mut();
            d.anterior = Some(d.itens.clone());
            f(&mut d.itens);
        }
        if self.salvar() {
            self.avisar(aviso);
        }
    }

    /// Mudança com a própria volta na tela: o "Desfazer" antigo deixa de valer.
    fn mudar_sem_desfazer(&self, f: impl FnOnce(&mut Vec<Item>)) {
        {
            let mut d = self.dados.borrow_mut();
            d.anterior = None;
            f(&mut d.itens);
        }
        self.tela(|app| app.set_aviso("".into()));
        self.salvar();
    }

    fn desfazer(&self) {
        let anterior = self.dados.borrow_mut().anterior.take();
        if let Some(antes) = anterior {
            self.mudar_sem_desfazer(|itens| *itens = antes);
        }
    }

    fn desenhar(&self) {
        let d = self.dados.borrow();
        let mut lista = vec![];
        for (secao, grupo) in regras::por_secao(&d.itens) {
            lista.push(titulo(secao));
            lista.extend(grupo.iter().map(|i| linha(&i.nome, i.qtd, false)));
        }
        let comprados: Vec<&Item> = d.itens.iter().filter(|i| i.comprado).collect();
        if !comprados.is_empty() {
            lista.push(titulo("Comprados"));
            lista.extend(comprados.iter().map(|i| linha(&i.nome, i.qtd, true)));
        }
        atualizar(&self.linhas_lista, lista);
        self.tela(|app| {
            app.set_faltam((d.itens.len() - comprados.len()) as i32);
            app.set_tem_comprados(!comprados.is_empty());
            let busca = app.get_busca();
            app.set_buscando(!busca.trim().is_empty());
            let nomes = if app.get_buscando() { achar(&busca, &d.itens) } else { do_menu(&app.get_menu_aberto()) };
            let na_lista: HashMap<String, u32> =
                d.itens.iter().filter(|i| !i.comprado).map(|i| (chave(&i.nome), i.qtd)).collect();
            let produto = |nome: &String| linha(nome, na_lista.get(&chave(nome)).copied().unwrap_or(0), false);
            atualizar(&self.linhas_produtos, nomes.iter().map(produto).collect());
        });
    }

    // Produtos

    /// Abre o menu e fecha o que estava aberto. Se já era ele, só fecha.
    fn abrir_menu(&self, nome: SharedString) {
        self.tela(|app| {
            let fechar = app.get_menu_aberto() == nome;
            app.set_menu_aberto(if fechar { "".into() } else { nome });
            app.set_escolhido("".into());
        });
        self.desenhar();
    }

    fn enviar(&self, nome: SharedString, quantidade: i32) {
        let qtd = quantidade.clamp(1, regras::MAX_QTD as i32) as u32;
        let (nome, secao) = regras::reconhecer(&nome, &self.dados.borrow().itens);
        let aviso = format!("{qtd} x {nome} na lista");
        let por = |itens: &mut Vec<Item>| regras::por_na_lista(itens, Item { nome, secao, qtd, comprado: false });
        self.tela(|app| {
            app.set_escolhido("".into());
            if app.get_buscando() {
                app.set_busca("".into());
                self.mudar(&aviso, por);
            } else {
                // O botão do produto já mostra que ele está na lista.
                self.mudar_sem_desfazer(por);
            }
        });
    }

    fn tirar(&self, nome: SharedString) {
        self.tela(|app| app.set_escolhido("".into()));
        self.mudar(&format!("{nome} saiu da lista"), |itens| {
            if let Some(i) = regras::posicao(itens, &nome) {
                itens.remove(i);
            }
        });
    }

    // Lista

    fn marcar_comprado(&self, nome: SharedString) {
        self.mudar_sem_desfazer(|itens| regras::alternar_comprado(itens, &nome));
    }

    fn tirar_comprados(&self) {
        self.mudar("Comprados tirados da lista", |itens| itens.retain(|i| !i.comprado));
    }

    fn outro_item(&self, texto: SharedString) {
        let item = regras::item_escrito(&texto, &self.dados.borrow().itens);
        if let Some(item) = item {
            self.mudar(&format!("{} x {} na lista", item.qtd, item.nome), |itens| regras::por_na_lista(itens, item));
        }
    }

    fn enviar_no_whatsapp(&self) {
        let texto = regras::texto_da_lista(&self.dados.borrow().itens);
        if webbrowser::open(&format!("https://wa.me/?text={}", para_link(&texto))).is_err() {
            self.avisar("Não consegui abrir o WhatsApp.");
        }
    }

    // Falar

    fn entender(&self) {
        self.tela(|app| {
            let entendido = regras::interpretar(&app.get_frase(), &self.dados.borrow().itens);
            if entendido.is_empty() {
                return app.set_frase_erro("Não entendi nenhum produto. Tente: acabou o café.".into());
            }
            let linhas: Vec<Linha> = entendido.iter().map(|i| linha(&i.nome, i.qtd, i.comprado)).collect();
            app.set_entendido(ModelRc::new(VecModel::from(linhas)));
            app.set_painel(Painel::Conferir);
            self.dados.borrow_mut().entendido = entendido;
        });
    }

    fn confirmar_frase(&self) {
        let entendido = std::mem::take(&mut self.dados.borrow_mut().entendido);
        self.tela(|app| {
            app.set_frase("".into());
            app.set_painel(Painel::Nenhum);
        });
        self.mudar("Anotado!", |itens| entendido.into_iter().for_each(|i| regras::por_na_lista(itens, i)));
    }

    fn abrir_site(&self) {
        if webbrowser::open(concat!(env!("CARGO_PKG_REPOSITORY"), "#readme")).is_err() {
            self.avisar("Não consegui abrir o navegador.");
        }
    }
}

fn do_menu(menu: &str) -> Vec<String> {
    PRODUTOS.iter().filter(|p| p.menu == menu).map(|p| p.nome.to_string()).collect()
}

fn achar(busca: &str, itens: &[Item]) -> Vec<String> {
    let procurado = normalizar(busca);
    let bate = |nome: &str| normalizar(nome).contains(&procurado);
    let achado = |p: &&Produto| bate(p.nome) || p.apelidos.iter().any(|a| bate(a));
    let mut nomes: Vec<String> = PRODUTOS.iter().filter(achado).map(|p| p.nome.to_string()).collect();
    // Primeiro o que começa com o texto, do nome mais curto ao mais longo.
    nomes.sort_by_cached_key(|nome| (!normalizar(nome).starts_with(&procurado), nome.chars().count()));
    nomes.truncate(MAX_ACHADOS);
    // O que foi escrito também pode ir para a lista, mesmo sem estar no arquivo.
    let (digitado, _) = regras::reconhecer(busca, itens);
    if !chave(&digitado).is_empty() && !nomes.iter().any(|nome| chave(nome) == chave(&digitado)) {
        nomes.push(digitado);
    }
    nomes
}

/// Codifica o texto para caber em um endereço.
fn para_link(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

macro_rules! ligar {
    ($controle:ident, $app:ident, $($evento:ident => $metodo:ident($($a:ident),*);)*) => {$({
        let c = $controle.clone();
        $app.$evento(move |$($a),*| c.$metodo($($a),*));
    })*};
}

/// Cria a janela com os dados guardados em `pasta`.
pub fn montar(pasta: &Path) -> Result<Janela, slint::PlatformError> {
    let arquivo = pasta.join("lista.txt");
    let (itens, danificada) =
        carregar(&arquivo).map_err(|e| slint::PlatformError::Other(format!("não consegui abrir os dados: {e}")))?;

    let janela = Janela::new()?;
    let app = janela.global::<App>();
    let c = Rc::new(Controle {
        janela: janela.as_weak(),
        arquivo,
        dados: RefCell::new(Dados { itens, ..Dados::default() }),
        linhas_produtos: Rc::default(),
        linhas_lista: Rc::default(),
    });
    app.set_versao(env!("CARGO_PKG_VERSION").into());
    app.set_licenca(include_str!("../LICENSE").trim().into());
    app.set_menus(ModelRc::new(VecModel::from_iter(menus().map(SharedString::from))));
    app.set_produtos(c.linhas_produtos.clone().into());
    app.set_lista(c.linhas_lista.clone().into());

    ligar!(c, app,
        on_buscar => desenhar();
        on_abrir_menu => abrir_menu(nome);
        on_enviar => enviar(nome, quantidade);
        on_tirar => tirar(nome);
        on_marcar_comprado => marcar_comprado(nome);
        on_tirar_comprados => tirar_comprados();
        on_outro_item => outro_item(texto);
        on_enviar_no_whatsapp => enviar_no_whatsapp();
        on_entender => entender();
        on_confirmar_frase => confirmar_frase();
        on_desfazer => desfazer();
        on_abrir_site => abrir_site();
    );

    c.desenhar();
    if danificada {
        c.avisar("Não consegui ler a lista guardada. Comecei uma nova.");
    }
    Ok(janela)
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    let pasta = app.internal_data_path().expect("o Android sempre informa a pasta do app");
    slint::android::init(app).expect("falha ao iniciar a tela");
    montar(&pasta).and_then(|janela| janela.run()).expect("falha ao abrir o app");
}
