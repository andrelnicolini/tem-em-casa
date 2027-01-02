# Escopo do app: "Tem em Casa"

Proposta de 1º de janeiro de 2027, **confirmada no mesmo dia**. Em 2 de janeiro, a seu pedido, o app virou uma **lista de compras com quantidade**. Este texto descreve o app de agora; o que saiu está em "O que mudou".
O nome é provisório; não pesquisei se está livre. Base: [relatório da pesquisa](relatorio-pesquisa.md).

## O que é

Um app que responde a uma pergunta de quem cuida da casa: **"o que preciso comprar, e quanto?"**. Ele cobre o que se consome: comida, limpeza, higiene, utilidades, bebê e pets. Não cobre móveis, roupas nem eletrodomésticos.

**A promessa:** montar a lista do mercado quase sem digitar e sem cadastrar produto por produto.

## Os diferenciais

1. **Produtos prontos.** São os 705 do arquivo que você enviou, em 25 menus, um para cada título do arquivo. O que não estiver lá pode ser escrito.
2. **Fale e pronto.** "Acabou o arroz, duas cenouras, comprei leite." O app mostra o que entendeu e só grava depois do "Certo".
3. **A lista na ordem do mercado.** Ela segue as mesmas categorias, e o que já foi comprado vai para o fim, marcado.

## As telas

São duas telas fixas, sem menu lateral.

```
┌─────────────────────────┐   ┌─────────────────────────┐
│  Tem em Casa      Sobre │   │  Tem em Casa      Sobre │
│  [ buscar...          ] │   │  [ outro item ] [+ pôr] │
│                         │   │                         │
│  v FRUTAS               │   │  FRUTAS                 │
│  Abacate      [Comprar] │   │  [ ] 2 x Abacaxi        │
│  Abacaxi                │   │                         │
│  [-] 2 [+]  [ Enviar ]  │   │  LIMPEZA                │
│  Acerola      [Comprar] │   │  [ ] 3 x Detergente     │
│                         │   │                         │
│  > LEGUMES E VERDURAS   │   │  COMPRADOS              │
│  > TEMPEROS FRESCOS     │   │  [x] 3 x Chuchu         │
│                         │   │                         │
│                         │   │  [ Enviar no WhatsApp ] │
│                         │   │                         │
│  Produtos  (🎤)  Lista  │   │  Produtos  (🎤)  Lista  │
└─────────────────────────┘   └─────────────────────────┘
```

A conferência da voz abre por cima da tela e some ao terminar.

## Como funciona

- Tocar em um menu mostra todos os produtos dele. Abre um por vez, e o nome do menu fica à vista enquanto a lista rola.
- **Comprar** abre a quantidade, que começa em 1 e muda com os botões de menos e mais. O produto só entra na lista depois de **Enviar**.
- O produto que já está na lista mostra a quantidade no lugar de "Comprar". Tocar nele muda a quantidade ou tira da lista.
- Na lista, tocar no produto marca como comprado e o leva para o fim. Tocar de novo desmarca. "Tirar os comprados" limpa.
- Tirar um produto, limpar os comprados e pôr algo pela busca, por "Outro item" ou pela fala têm o botão "Desfazer".
- A cor nunca é o único sinal: tudo também aparece escrito. Letras e botões são grandes, em tons de azul, com modo escuro.
- A lista vai para o WhatsApp como texto comum, só com o que falta comprar. Quem recebe não precisa do app.
- Funciona sem internet. Ditar pelo teclado pode depender dela.
- Não pede cadastro, e-mail nem senha. Os dados ficam no aparelho.

## O que mudou em 2 de janeiro de 2027

| Saiu | No lugar |
|---|---|
| Tem, Acabando e Acabou | "Comprar", com quantidade |
| Os cerca de 600 produtos antigos | Os 705 do seu arquivo |
| Conferir a casa, e a escolha de produtos do primeiro uso | Nada: o app já abre nos menus |
| Cópia da casa e o lembrete dela | Nada: a lista é curta e pode ir pelo WhatsApp |

Quem atualiza encontra na lista o que estava "Acabando" ou "Acabou". Os dados antigos continuam guardados no aparelho.

## O que fica fora da primeira versão

| Fora | Motivo |
|---|---|
| Nota fiscal por QR Code | Já existe em vários apps, varia por estado e exige servidor |
| Casa compartilhada em tempo real | Exige conta e servidor. É a primeira candidata para a etapa 2 |
| Validade dos produtos | Pede uma data por item, o trabalho manual que queremos evitar |
| Código de barras | Sem marcas nem preços, não faz falta |
| Receitas, preços, gastos, gráficos | Outro produto. Traria telas e menus |
| Anúncios, assinatura | Primeiro provar que o app é usado |

## Como construir

**Decisão sua, em 01/01/2027:** aplicativo nativo em **Rust + Slint**, para celular e notebook. No mesmo dia, depois da versão 0.1.0, você decidiu ficar só com o **Android**. Detalhes no [plano](plano.md).

| Caminho | A favor | Contra |
|---|---|---|
| **Nativo em Rust + Slint (escolhido)** | Rápido, funciona sem internet, pode ir para a loja | Precisa instalar. iPhone exige um Mac para gerar. A voz passa pelo teclado |
| App que abre por um link | Nada para instalar, serve para iPhone | Não aparece na loja |
| Robô no WhatsApp | Nada para instalar | Ruim para escolher entre muitos produtos. Depende de servidor |

Aparece uma tela por vez. Com o celular deitado, **Produtos** e **Lista** ficam lado a lado.

## Riscos conhecidos

- **Voz:** o Slint não tem reconhecimento de voz próprio. Nesta versão a pessoa dita pelo microfone do teclado do celular. O app entende a frase e pede confirmação.
- **Perda do aparelho:** sem conta, a lista se perde junto, a menos que o backup do Android esteja ligado.
- **Dois aparelhos não conversam sozinhos:** cada um tem a sua lista. O WhatsApp leva só o texto.
- **Quantidades grandes:** só com os botões de menos e mais, 30 unidades pedem 29 toques. Por enquanto, "Outro item" e a fala aceitam o número direto.
- **Licença do Slint:** o uso gratuito exige mostrar o aviso "Made with Slint" no app. Ele fica na tela "Sobre".

## Como saber se deu certo

São metas minhas, para você ajustar. Teste com 5 donas de casa, por 4 semanas, para cobrir uma compra do mês:

- Lista da semana montada em menos de 3 minutos, sem ajuda.
- Nenhum produto comprado em dobro por causa da lista.
- Pelo menos 3 das 5 ainda usando na quarta semana.

## Etapas

1. **Primeira versão:** tudo o que está descrito acima.
2. **Depois do teste, conforme o que pedirem:** casa compartilhada, aviso do que deve estar acabando, nota fiscal, validade.
