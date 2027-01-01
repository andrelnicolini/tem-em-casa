# Plano da primeira versão

**Base:** [escopo confirmado](escopo-app.md) em 01/01/2027.
**Técnica:** Rust + Slint 1.19, só para Android desde a versão 0.1.1. A única outra biblioteca é a `webbrowser`, que abre o WhatsApp.

## Arquivos

| Arquivo | Responsabilidade |
|---|---|
| `src/produtos.rs` | Categorias, cerca de 100 produtos do primeiro uso e mais 500 para a busca e a frase, com apelidos ("miojo", "cândida") |
| `src/regras.rs` | Regras puras, com testes: estados, lista, ronda, frase, cópia |
| `src/lib.rs` | Liga as regras às telas, grava os dados, entrada do Android |
| `ui/app.slint` | Telas e cores dos modos claro e escuro |
| `ui/icones/`, `ui/desenhos/`, `ui/logo.svg` | Ícones flat, ilustrações e logo |
| `ui/fontes/` | Fonte Jost e a licença dela |
| `android/` | Ícone, licenças de terceiros e o script que as junta |
| `tests/telas.rs` | Testes que tocam nos botões como uma pessoa |

## Decisões

- Item: nome, categoria, estado (tem, acabando, acabou) e `visto`, a data da última confirmação. Zero é nunca.
- Dois itens são o mesmo se o nome coincide sem acento, maiúscula ou plural.
- Ronda: até 15 itens que não acabaram e não foram confirmados nas últimas 12 horas, do mais antigo ao mais novo.
- A frase é interpretada por regras no próprio aparelho, sem serviço de IA.
- O arquivo gravado e a cópia usam o mesmo formato de texto, uma linha por item.
- Gravação em arquivo temporário e troca, para não perder dados se o aparelho desligar no meio.

## Falhas que precisam de teste

1. Fala sem pontuação: "acabou o arroz comprei leite".
2. Verbo depois do produto: "o arroz acabou e o leite está acabando".
3. Nomes que contêm outros: "creme de leite", "leite sem lactose", "saco de lixo".
4. Cópia errada ou estragada não pode apagar a casa.
5. Dados gravados ilegíveis não podem ser sobrescritos em silêncio.
6. Item marcado por engano no mercado precisa continuar visível para desmarcar.
7. Falha ao gravar precisa aparecer na tela.

## Como gerar

O caminho desta pasta é longo demais para o Windows. Se a compilação falhar por isso, defina `CARGO_TARGET_DIR` com uma pasta curta, como `C:\tec`.

- Testes: `cargo test`
- Licenças de terceiros, quando uma biblioteca mudar: `python android/licencas.py`
- Android: `cargo apk build --lib --release`, com `CARGO_APK_RELEASE_KEYSTORE` e `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` apontando para a chave de assinatura

As versões publicadas usam uma chave de assinatura própria, que fica fora do projeto. Sem ela não dá para atualizar o app.
