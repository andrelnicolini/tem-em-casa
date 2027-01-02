# Plano da primeira versão

**Base:** [escopo](escopo-app.md) confirmado em 01/01/2027 e mudado em 02/01/2027.
**Técnica:** Rust + Slint 1.19, só para Android desde a versão 0.1.1. A única outra biblioteca é a `webbrowser`, que abre o WhatsApp.

## Arquivos

| Arquivo | Responsabilidade |
|---|---|
| `src/produtos.md` | Os 705 produtos, no arquivo como você enviou. Para mudar a lista, troque este arquivo |
| `src/produtos.rs` | Lê o arquivo acima, dá o nome curto de cada menu e os apelidos ("miojo", "cândida") |
| `src/regras.rs` | Regras puras, com testes: lista, quantidade, comprados, frase, arquivo gravado |
| `src/lib.rs` | Liga as regras às telas, grava os dados, entrada do Android |
| `ui/app.slint` | Telas e cores dos modos claro e escuro |
| `ui/icones/`, `ui/desenhos/`, `ui/logo.svg` | Ícones flat, ilustrações e logo |
| `ui/fontes/` | Fonte Jost e a licença dela |
| `android/` | Ícone, licenças de terceiros e o script que as junta |
| `tests/telas.rs` | Testes que tocam nos botões como uma pessoa |

## Decisões

- Item da lista: nome, seção, quantidade (de 1 a 999) e se já foi comprado.
- Dois itens são o mesmo se o nome coincide sem acento, maiúscula ou plural.
- Os menus são os títulos do arquivo de produtos, na mesma ordem. Um título sem nome curto em `MENUS` aparece como está no arquivo, com o ícone de "Outros".
- A frase é interpretada por regras no próprio aparelho, sem serviço de IA.
- A lista é gravada em `lista.txt`, uma linha por item. O `casa.txt`, das versões até a 0.2.3, só é lido enquanto ela não existe, e nunca é alterado.
- As linhas dos menus não vigiam a própria altura: com isso, abrir um menu de 67 produtos levava 7 segundos.
- Gravação em arquivo temporário e troca, para não perder dados se o aparelho desligar no meio.

## Falhas que precisam de teste

1. Fala sem pontuação: "acabou o arroz comprei leite".
2. Verbo depois do produto: "o arroz acabou e o leite está acabando".
3. Nomes que contêm outros: "creme de leite", "leite sem lactose", "saco de lixo".
4. Cada um dos 705 produtos, falado com quantidade, precisa virar ele mesmo.
5. "500 gramas de queijo" não são 500 queijos.
6. Dados gravados ilegíveis não podem ser sobrescritos em silêncio.
7. Item marcado por engano no mercado precisa continuar visível para desmarcar.
8. Falha ao gravar precisa aparecer na tela.
9. Abrir o maior menu não pode travar, e a quantidade precisa abrir à vista.

## Como gerar

O caminho desta pasta é longo demais para o Windows. Se a compilação falhar por isso, defina `CARGO_TARGET_DIR` com uma pasta curta, como `C:\tec`.

- Testes: `cargo test`
- Licenças de terceiros, quando uma biblioteca mudar: `python android/licencas.py`
- Android: `cargo apk build --lib --release`, com `CARGO_APK_RELEASE_KEYSTORE` e `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` apontando para a chave de assinatura

As versões publicadas usam uma chave de assinatura própria, que fica fora do projeto. Sem ela não dá para atualizar o app.
