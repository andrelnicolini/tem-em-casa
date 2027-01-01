# Plano da primeira versão

**Base:** [escopo confirmado](escopo-app.md) em 01/01/2027.
**Técnica:** Rust + Slint 1.19, um só código para Windows e Android. A única outra biblioteca é a `webbrowser`, que abre o WhatsApp e já é usada pelo próprio Slint.

## Arquivos

| Arquivo | Responsabilidade |
|---|---|
| `src/produtos.rs` | Categorias e cerca de 100 produtos, com apelidos ("miojo", "cândida") |
| `src/regras.rs` | Regras puras, com testes: estados, lista, ronda, frase, cópia |
| `src/lib.rs` | Liga as regras às telas, grava os dados, entrada do Android |
| `src/main.rs` | Entrada do notebook |
| `ui/app.slint` | Telas |
| `instalador/` | Receita do `.msi` e script que o gera, com as licenças de terceiros |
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
- Notebook: `cargo build --release`
- Instalador: `python instalador/gerar.py <pasta do WiX 3.14> <tem-em-casa.exe> <saida.msi>`, depois do passo anterior
- Android: `cargo apk build --lib --release`, com `CARGO_APK_RELEASE_KEYSTORE` e `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` apontando para a chave de assinatura

O APK gerado até aqui usa a chave de teste deste computador. Para a loja é preciso uma chave própria, guardada com cuidado: sem ela não dá para atualizar o app. Falta também incluir no APK as licenças de terceiros, como já acontece no `.msi`.
