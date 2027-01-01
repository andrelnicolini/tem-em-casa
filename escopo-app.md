# Escopo do app: "Tem em Casa"

Proposta de 1º de janeiro de 2027, **confirmada no mesmo dia**.
O nome é provisório; não pesquisei se está livre. Base: [relatório da pesquisa](relatorio-pesquisa.md).

## O que é

Um app que responde a duas perguntas de quem cuida da casa: **"ainda tem?"** e **"o que preciso comprar?"**. Ele cobre o que se consome: comida, limpeza, higiene, bebê e pets. Não cobre móveis, roupas nem eletrodomésticos.

**A promessa:** manter a casa em dia sem contar, sem digitar e sem cadastrar produto por produto.

## Os diferenciais

1. **Sem números.** Cada item tem três estados: **Tem**, **Acabando** e **Acabou**. Um toque muda o estado.
2. **Fale e pronto.** "Acabou o arroz e o detergente, comprei leite." O app mostra o que entendeu e só grava depois do "Certo".
3. **Conferir a casa.** Antes da compra, o app mostra um item por vez, com três botões grandes. São no máximo 15 itens, começando pelos que estão há mais tempo sem confirmação. É isso que impede o estoque de ficar errado.
4. **Casa já montada.** No primeiro uso aparecem cerca de 100 produtos comuns no Brasil. A pessoa só toca nos que usa. Outros 500, tirados das seções de atacados, aparecem na busca e na fala.

## As telas

São duas telas fixas, sem menu lateral.

```
┌─────────────────────────┐   ┌─────────────────────────┐
│  Minha casa             │   │  Comprar            (3) │
│  [ buscar...          ] │   │                         │
│                         │   │  MERCEARIA              │
│  MERCEARIA              │   │  [ ] Arroz              │
│  Arroz        ● Acabou  │   │  [ ] Café    ● Acabando │
│  Feijão       ● Tem     │   │                         │
│  Café         ● Acabando│   │  LIMPEZA                │
│                         │   │  [ ] Detergente         │
│  LIMPEZA                │   │                         │
│  Detergente   ● Acabou  │   │  [+ outro item]         │
│                         │   │                         │
│  [ Conferir a casa ]    │   │  [ Enviar no WhatsApp ] │
│                         │   │                         │
│   Casa    (🎤)  Comprar │   │   Casa    (🎤)  Comprar │
└─────────────────────────┘   └─────────────────────────┘
```

A escolha inicial dos produtos aparece uma única vez. "Conferir a casa" e a confirmação da voz abrem por cima da tela e somem ao terminar.

## Como funciona

- Item **Acabando** ou **Acabou** entra sozinho na lista de compras.
- Item marcado como comprado volta sozinho para **Tem**. Por isso a compra já atualiza a casa, mesmo sem nota fiscal.
- Tocar de novo corrige a situação de um produto. As outras mudanças na casa têm o botão "Desfazer".
- A cor nunca é o único sinal: o estado também aparece escrito. Letras e botões são grandes.
- A lista de compras segue as seções do mercado e mostra um selo no que está só acabando. Ela vai para o WhatsApp como texto comum. Quem recebe não precisa do app.
- Funciona sem internet. Ditar pelo teclado pode depender dela.
- Não pede cadastro, e-mail nem senha. Os dados da casa ficam no aparelho.
- "Cópia da casa", na tela Sobre, transforma a casa em um texto, que a pessoa copia e cola numa conversa do WhatsApp. Para restaurar, basta colar de volta no app.

## O que fica fora da primeira versão

| Fora | Motivo |
|---|---|
| Nota fiscal por QR Code | Já existe em vários apps, varia por estado e exige servidor |
| Casa compartilhada em tempo real | Exige conta e servidor. É a primeira candidata para a etapa 2 |
| Validade dos produtos | Pede uma data por item, o trabalho manual que queremos evitar |
| Código de barras | Sem quantidades nem marcas, não faz falta |
| Receitas, preços, gastos, gráficos | Outro produto. Traria telas e menus |
| Anúncios, assinatura | Primeiro provar que o app é usado |

## Como construir

**Decisão sua, em 01/01/2027:** aplicativo nativo em **Rust + Slint**, para celular e notebook. No mesmo dia, depois da versão 0.1.0, você decidiu ficar só com o **Android**. Detalhes no [plano](plano.md).

| Caminho | A favor | Contra |
|---|---|---|
| **Nativo em Rust + Slint (escolhido)** | Rápido, funciona sem internet, pode ir para a loja | Precisa instalar. iPhone exige um Mac para gerar. A voz passa pelo teclado |
| App que abre por um link | Nada para instalar, serve para iPhone | Não aparece na loja |
| Robô no WhatsApp | Nada para instalar | Ruim para ver a casa inteira. Depende de servidor |

Aparece uma tela por vez. Com o celular deitado, **Casa** e **Comprar** ficam lado a lado.

## Riscos conhecidos

- **Voz:** o Slint não tem reconhecimento de voz próprio. Nesta versão a pessoa dita pelo microfone do teclado do celular. O app entende a frase e pede confirmação.
- **Perda do aparelho:** sem conta, os dados dependem da cópia. O app lembra de guardá-la.
- **Dois aparelhos não conversam sozinhos:** cada um tem a sua casa. A cópia leva os dados de um para o outro.
- **Licença do Slint:** o uso gratuito exige mostrar o aviso "Made with Slint" no app. Ele fica na tela "Sobre".

## Como saber se deu certo

São metas minhas, para você ajustar. Teste com 5 donas de casa, por 4 semanas, para cobrir uma compra do mês:

- Casa montada em menos de 3 minutos, sem ajuda.
- Casa conferida em menos de 2 minutos.
- Pelo menos 3 das 5 ainda usando na quarta semana.

## Etapas

1. **Primeira versão:** tudo o que está descrito acima.
2. **Depois do teste, conforme o que pedirem:** casa compartilhada, aviso do que deve estar acabando, nota fiscal, validade.
