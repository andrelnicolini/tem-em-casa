mod produtos;
mod regras;

use produtos::{CATALOGO, produtos};
use regras::{Casa, Estado, Item, chave, normalizar};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

slint::include_modules!();

const LEMBRAR_COPIA_DEPOIS_DE: u64 = 15 * 24 * 3600;

fn agora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl From<Estado> for Situacao {
    fn from(e: Estado) -> Self {
        match e {
            Estado::Tem => Situacao::Tem,
            Estado::Acabando => Situacao::Acabando,
            Estado::Acabou => Situacao::Acabou,
        }
    }
}

impl From<Situacao> for Estado {
    fn from(s: Situacao) -> Self {
        match s {
            Situacao::Tem => Estado::Tem,
            Situacao::Acabando => Estado::Acabando,
            Situacao::Acabou => Estado::Acabou,
        }
    }
}

fn linha(tipo: TipoLinha, nome: &str, estado: Estado, marcado: bool) -> Linha {
    Linha { tipo, nome: nome.into(), situacao: estado.into(), marcado }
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

/// Devolve a casa (None: primeiro uso) e se havia dados ilegíveis, que ficam guardados em outro arquivo.
/// Err: o arquivo existe, mas não abriu. Seguir adiante gravaria por cima dele.
fn carregar(arquivo: &Path) -> std::io::Result<(Option<Casa>, bool)> {
    let casa = match std::fs::read(arquivo) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok((None, false)),
        lido => String::from_utf8(lido?).ok().and_then(|t| regras::ler_copia(&t, agora())),
    };
    let danificada = casa.is_none();
    if danificada {
        std::fs::rename(arquivo, arquivo.with_extension(format!("danificado-{}", agora())))?;
    }
    Ok((casa, danificada))
}

// ---------- Ligação entre regras e telas ----------

struct Dados {
    casa: Casa,
    montada: bool,
    /// Itens antes da última mudança, para o "Desfazer".
    anterior: Option<Vec<Item>>,
    escolhidos: HashSet<SharedString>,
    /// Comprados que continuam na lista, com o estado que tinham antes.
    comprados: HashMap<String, Estado>,
    entendido: Vec<(regras::Produto, Estado)>,
    ronda: Vec<String>,
    respondidos: Vec<Vec<Item>>,
    item_aberto: String,
}

struct Controle {
    janela: slint::Weak<Janela>,
    arquivo: PathBuf,
    dados: RefCell<Dados>,
    linhas_casa: Rc<VecModel<Linha>>,
    linhas_comprar: Rc<VecModel<Linha>>,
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
        let texto = regras::gerar_copia(&self.dados.borrow().casa);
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
            d.anterior = Some(d.casa.itens.clone());
            f(&mut d.casa.itens);
        }
        if self.salvar() {
            self.avisar(aviso);
        }
    }

    /// Mudança com a própria volta na tela: o "Desfazer" antigo deixa de valer.
    fn mudar_sem_desfazer(&self, f: impl FnOnce(&mut Dados)) -> bool {
        {
            let mut d = self.dados.borrow_mut();
            d.anterior = None;
            f(&mut d);
        }
        self.tela(|app| app.set_aviso("".into()));
        self.salvar()
    }

    fn desfazer(&self) {
        let anterior = self.dados.borrow_mut().anterior.take();
        if let Some(itens) = anterior {
            self.mudar_sem_desfazer(|d| d.casa.itens = itens);
        }
    }

    fn desenhar(&self) {
        let mut d = self.dados.borrow_mut();
        let Dados { casa, comprados, .. } = &mut *d;
        comprados.retain(|k, _| casa.itens.iter().any(|i| i.estado == Estado::Tem && chave(&i.nome) == *k));

        let mut compras = vec![];
        let mut faltam = 0;
        for grupo in [Estado::Acabou, Estado::Acabando] {
            let mut itens: Vec<_> = casa
                .itens
                .iter()
                .map(|i| (i, comprados.get(&chave(&i.nome))))
                .filter(|(i, antes)| *antes.unwrap_or(&i.estado) == grupo)
                .collect();
            itens.sort_by_key(|(i, _)| normalizar(&i.nome));
            if !itens.is_empty() {
                compras.push(linha(TipoLinha::Titulo, grupo.nome(), grupo, false));
            }
            faltam += itens.iter().filter(|(_, antes)| antes.is_none()).count();
            compras.extend(itens.iter().map(|(i, antes)| linha(TipoLinha::Item, &i.nome, i.estado, antes.is_some())));
        }
        atualizar(&self.linhas_comprar, compras);

        let ultima = casa.ultima_copia.max(casa.criada_em);
        let lembrar = d.montada && !d.casa.itens.is_empty() && agora().saturating_sub(ultima) > LEMBRAR_COPIA_DEPOIS_DE;
        self.tela(|app| {
            app.set_montada(d.montada);
            app.set_faltam(faltam as i32);
            app.set_tem_comprados(!d.comprados.is_empty());
            app.set_lembrar_copia(lembrar);
            atualizar(&self.linhas_casa, linhas_da_casa(&d.casa.itens, &app.get_busca()));
        });
    }

    // Primeiro uso

    fn desenhar_grupos(&self) {
        let d = self.dados.borrow();
        let grupos: Vec<Grupo> = CATALOGO
            .iter()
            .map(|(cat, _)| {
                let opcoes: Vec<Opcao> = produtos()
                    .filter(|p| p.cat == *cat)
                    .map(|p| Opcao { nome: p.nome.into(), marcado: d.escolhidos.contains(p.nome) })
                    .collect();
                Grupo { nome: (*cat).into(), opcoes: ModelRc::new(VecModel::from(opcoes)) }
            })
            .filter(|g| g.opcoes.row_count() > 0)
            .collect();
        self.tela(|app| app.set_grupos(ModelRc::new(VecModel::from(grupos))));
    }

    fn escolher(&self, nome: SharedString) {
        let mut d = self.dados.borrow_mut();
        let marcado = d.escolhidos.insert(nome.clone());
        if !marcado {
            d.escolhidos.remove(&nome);
        }
        self.tela(|app| {
            app.set_escolhidos(d.escolhidos.len() as i32);
            for g in app.get_grupos().iter() {
                if let Some(i) = g.opcoes.iter().position(|o| o.nome == nome) {
                    g.opcoes.set_row_data(i, Opcao { nome: nome.clone(), marcado });
                }
            }
        });
    }

    fn montar_casa(&self) {
        let gravou = self.mudar_sem_desfazer(|d| {
            d.casa.criada_em = agora();
            d.casa.itens = produtos()
                .filter(|p| d.escolhidos.contains(p.nome))
                .map(|p| Item { nome: p.nome.into(), cat: p.cat, estado: Estado::Tem, visto: 0 })
                .collect();
            d.montada = true;
        });
        if gravou {
            self.avisar("Casa montada! Faça a ronda para dizer o que falta.");
        }
    }

    // Casa

    fn mudar_situacao(&self, nome: SharedString) {
        let atual = self.dados.borrow().casa.itens.iter().find(|i| i.nome == *nome).cloned();
        if let Some(item) = atual {
            let estado = item.estado.proximo();
            self.mudar(&format!("{}: {}", item.nome, estado.nome()), |itens| {
                regras::marcar(itens, &item.nome, item.cat, estado, agora());
            });
        }
    }

    fn por_em_casa(&self, nome: SharedString) {
        let p = regras::reconhecer(&nome, &self.dados.borrow().casa.itens);
        self.tela(|app| app.set_busca("".into()));
        self.mudar(&format!("{} está em casa", p.nome), |itens| {
            regras::marcar(itens, &p.nome, p.cat, Estado::Tem, agora());
        });
    }

    fn abrir_item(&self, nome: SharedString) {
        let mut d = self.dados.borrow_mut();
        let Some(i) = regras::posicao(&d.casa.itens, &nome) else { return };
        let cat = CATALOGO.iter().position(|(c, _)| *c == d.casa.itens[i].cat).unwrap_or(0);
        d.item_aberto = nome.to_string();
        self.tela(|app| {
            app.set_item_nome(nome);
            app.set_item_cat(cat as i32);
            app.set_item_erro("".into());
            app.set_painel(Painel::Item);
        });
    }

    fn salvar_item(&self) {
        self.tela(|app| {
            let nome = regras::limpar_nome(&app.get_item_nome());
            let (atual, destino) = {
                let d = self.dados.borrow();
                (regras::posicao(&d.casa.itens, &d.item_aberto), regras::posicao(&d.casa.itens, &nome))
            };
            let Some(i) = atual else { return app.set_painel(Painel::Nenhum) };
            if nome.is_empty() {
                return app.set_item_erro("Escreva um nome.".into());
            }
            if destino.is_some_and(|x| x != i) {
                return app.set_item_erro("Já existe um produto com esse nome.".into());
            }
            let cat = CATALOGO.get(app.get_item_cat() as usize).map_or(produtos::OUTROS, |(c, _)| c);
            app.set_painel(Painel::Nenhum);
            self.mudar(&format!("{nome} foi salvo"), |itens| (itens[i].nome, itens[i].cat) = (nome.clone(), cat));
        });
    }

    fn tirar_item(&self) {
        let nome = self.dados.borrow().item_aberto.clone();
        self.tela(|app| app.set_painel(Painel::Nenhum));
        self.mudar(&format!("{nome} saiu da casa"), |itens| itens.retain(|i| i.nome != nome));
    }

    // Comprar

    fn marcar_comprado(&self, nome: SharedString) {
        self.mudar_sem_desfazer(|d| {
            let Some(i) = regras::posicao(&d.casa.itens, &nome) else { return };
            let item = &mut d.casa.itens[i];
            let k = chave(&item.nome);
            item.visto = agora();
            item.estado = match d.comprados.remove(&k) {
                Some(antes) => antes,
                None => {
                    d.comprados.insert(k, item.estado);
                    Estado::Tem
                }
            };
        });
    }

    fn limpar_comprados(&self) {
        self.dados.borrow_mut().comprados.clear();
        self.desenhar();
    }

    fn outro_item(&self, texto: SharedString) {
        let p = regras::reconhecer(&texto, &self.dados.borrow().casa.itens);
        if !p.nome.is_empty() {
            self.mudar(&format!("{} está na lista", p.nome), |itens| {
                regras::marcar(itens, &p.nome, p.cat, Estado::Acabou, agora());
            });
        }
    }

    fn enviar_lista(&self) {
        let texto = regras::texto_da_lista(&self.dados.borrow().casa.itens);
        if webbrowser::open(&format!("https://wa.me/?text={}", para_link(&texto))).is_err() {
            self.avisar("Não consegui abrir o WhatsApp.");
        }
    }

    // Falar

    fn entender(&self) {
        self.tela(|app| {
            let entendido = regras::interpretar(&app.get_frase(), &self.dados.borrow().casa.itens);
            if entendido.is_empty() {
                return app.set_frase_erro("Não entendi nenhum produto. Tente: acabou o café.".into());
            }
            let linhas: Vec<Linha> =
                entendido.iter().map(|(p, e)| linha(TipoLinha::Item, &p.nome, *e, p.novo)).collect();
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
        self.mudar("Anotado!", |itens| {
            for (p, estado) in &entendido {
                regras::marcar(itens, &p.nome, p.cat, *estado, agora());
            }
        });
    }

    // Ronda

    fn comecar_ronda(&self) {
        {
            let mut d = self.dados.borrow_mut();
            d.ronda = regras::ronda(&d.casa.itens, agora());
            d.respondidos.clear();
            d.anterior = None;
        }
        self.tela(|app| {
            app.set_aviso("".into());
            app.set_painel(Painel::Ronda);
        });
        self.desenhar_ronda();
    }

    fn desenhar_ronda(&self) {
        let d = self.dados.borrow();
        let pos = d.respondidos.len();
        self.tela(|app| {
            app.set_ronda_pos(pos as i32);
            app.set_ronda_total(d.ronda.len() as i32);
            app.set_ronda_mais(!regras::ronda(&d.casa.itens, agora()).is_empty());
            if let Some(nome) = d.ronda.get(pos) {
                app.set_ronda_nome(nome.into());
                let cat = regras::posicao(&d.casa.itens, nome).map_or("", |i| d.casa.itens[i].cat);
                app.set_ronda_cat(cat.into());
            }
        });
    }

    fn responder_ronda(&self, situacao: Situacao) {
        self.mudar_sem_desfazer(|d| {
            let Some(nome) = d.ronda.get(d.respondidos.len()).cloned() else { return };
            d.respondidos.push(d.casa.itens.clone());
            if let Some(i) = regras::posicao(&d.casa.itens, &nome) {
                let item = &mut d.casa.itens[i];
                (item.estado, item.visto) = (situacao.into(), agora());
            }
        });
        self.desenhar_ronda();
    }

    fn voltar_ronda(&self) {
        self.mudar_sem_desfazer(|d| {
            if let Some(itens) = d.respondidos.pop() {
                d.casa.itens = itens;
            }
        });
        self.desenhar_ronda();
    }

    fn abrir_site(&self) {
        if webbrowser::open(concat!(env!("CARGO_PKG_REPOSITORY"), "#readme")).is_err() {
            self.avisar("Não consegui abrir o navegador.");
        }
    }

    // Cópia

    fn abrir_copia(&self) {
        let texto = regras::gerar_copia(&self.dados.borrow().casa);
        self.tela(|app| {
            app.set_copia_texto(texto.into());
            app.set_copia_colada("".into());
            app.set_copia_erro("".into());
            app.set_painel(Painel::Copia);
        });
    }

    fn copiada(&self) {
        self.mudar_sem_desfazer(|d| d.casa.ultima_copia = agora());
        self.avisar("Copiado! Agora cole no WhatsApp.");
    }

    fn restaurar(&self) {
        self.tela(|app| {
            let lida = regras::ler_copia(&app.get_copia_colada(), agora()).filter(|c| !c.itens.is_empty());
            let Some(lida) = lida else {
                return app.set_copia_erro("Esse texto não é uma cópia do Tem em Casa. Sua casa não mudou.".into());
            };
            {
                let mut d = self.dados.borrow_mut();
                d.casa.criada_em = lida.criada_em;
                d.casa.ultima_copia = agora();
                d.comprados.clear();
            }
            app.set_painel(Painel::Nenhum);
            let primeiro_uso = !std::mem::replace(&mut self.dados.borrow_mut().montada, true);
            self.mudar("Casa restaurada", |itens| *itens = lida.itens);
            if primeiro_uso {
                self.dados.borrow_mut().anterior = None;
                app.set_pode_desfazer(false);
            }
        });
    }
}

fn linhas_da_casa(itens: &[Item], busca: &str) -> Vec<Linha> {
    let procurado = normalizar(busca);
    let bate = |nome: &str| normalizar(nome).contains(&procurado);
    let mut linhas = vec![];
    for (cat, _) in CATALOGO {
        let mut grupo: Vec<_> = itens.iter().filter(|i| i.cat == *cat && bate(&i.nome)).collect();
        grupo.sort_by_key(|i| normalizar(&i.nome));
        if !grupo.is_empty() {
            linhas.push(linha(TipoLinha::Titulo, cat, Estado::Tem, false));
        }
        linhas.extend(grupo.iter().map(|i| linha(TipoLinha::Item, &i.nome, i.estado, false)));
    }
    if !procurado.is_empty() {
        let sugestoes = produtos()
            .filter(|p| bate(p.nome) || p.apelidos.iter().any(|a| bate(a)))
            .filter(|p| regras::posicao(itens, p.nome).is_none())
            .take(8);
        linhas.extend(sugestoes.map(|p| linha(TipoLinha::Sugestao, p.nome, Estado::Tem, false)));
        let digitado = regras::reconhecer(busca, itens);
        let ja_aparece = linhas.iter().any(|l| l.tipo != TipoLinha::Titulo && chave(&l.nome) == chave(&digitado.nome));
        if digitado.novo && !digitado.nome.is_empty() && !ja_aparece {
            linhas.push(linha(TipoLinha::Sugestao, &digitado.nome, Estado::Tem, false));
        }
    }
    linhas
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
    ($controle:ident, $app:ident, $($evento:ident => $metodo:ident($($a:ident)?);)*) => {$({
        let c = $controle.clone();
        $app.$evento(move |$($a)?| c.$metodo($($a)?));
    })*};
}

/// Cria a janela com os dados guardados em `pasta`.
pub fn montar(pasta: &Path) -> Result<Janela, slint::PlatformError> {
    let arquivo = pasta.join("casa.txt");
    let (casa, danificada) =
        carregar(&arquivo).map_err(|e| slint::PlatformError::Other(format!("não consegui abrir os dados: {e}")))?;

    let janela = Janela::new()?;
    let app = janela.global::<App>();
    let c = Rc::new(Controle {
        janela: janela.as_weak(),
        arquivo,
        dados: RefCell::new(Dados {
            montada: casa.is_some(),
            casa: casa.unwrap_or_default(),
            anterior: None,
            escolhidos: HashSet::new(),
            comprados: HashMap::new(),
            entendido: vec![],
            ronda: vec![],
            respondidos: vec![],
            item_aberto: String::new(),
        }),
        linhas_casa: Rc::default(),
        linhas_comprar: Rc::default(),
    });
    app.set_versao(env!("CARGO_PKG_VERSION").into());
    app.set_licenca(include_str!("../LICENSE").trim().into());
    app.set_celular(cfg!(target_os = "android"));
    app.set_casa(c.linhas_casa.clone().into());
    app.set_comprar(c.linhas_comprar.clone().into());
    let categorias: Vec<SharedString> = CATALOGO.iter().map(|(cat, _)| (*cat).into()).collect();
    app.set_categorias(ModelRc::new(VecModel::from(categorias)));

    ligar!(c, app,
        on_escolher => escolher(nome);
        on_montar_casa => montar_casa();
        on_buscar => desenhar();
        on_mudar_situacao => mudar_situacao(nome);
        on_por_em_casa => por_em_casa(nome);
        on_abrir_item => abrir_item(nome);
        on_salvar_item => salvar_item();
        on_tirar_item => tirar_item();
        on_marcar_comprado => marcar_comprado(nome);
        on_limpar_comprados => limpar_comprados();
        on_outro_item => outro_item(texto);
        on_enviar_lista => enviar_lista();
        on_entender => entender();
        on_confirmar_frase => confirmar_frase();
        on_comecar_ronda => comecar_ronda();
        on_responder_ronda => responder_ronda(situacao);
        on_voltar_ronda => voltar_ronda();
        on_abrir_copia => abrir_copia();
        on_copiada => copiada();
        on_restaurar => restaurar();
        on_desfazer => desfazer();
        on_abrir_site => abrir_site();
    );

    c.desenhar_grupos();
    c.desenhar();
    if danificada {
        c.avisar("Não consegui ler seus dados. Se tiver uma cópia, restaure.");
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
