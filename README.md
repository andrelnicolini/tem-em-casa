# Tem em Casa

App simples para montar a lista de compras do mercado: escolha os produtos por categoria, diga quantos e marque o que já comprou. Sem cadastro e sem internet.

![As telas do Tem em Casa no celular](imagens/celular.png)

## Como instalar no celular

Precisa de um celular com Android 8 ou mais novo, de 64 bits.

1. No celular, baixe o arquivo `.apk` na página de [versões](https://github.com/andrelnicolini/tem-em-casa/releases).
2. Abra o arquivo e toque em "Instalar". O Android pede permissão para instalar fora da loja e pode avisar que não conhece o app.
3. Para atualizar, instale a versão nova por cima. A lista continua.

## Como usar

- **Produtos:** são 705, em 25 menus, como Frutas, Limpeza e Pet Shop. Toque em um menu para ver todos os produtos dele.
- **Comprar:** toque em "Comprar", escolha a quantidade com os botões de menos e mais e toque em "Enviar". Só então o produto vai para a lista.
- **Buscar:** escreva uma parte do nome. Se o app não conhecer o produto, ele aceita o nome que você escreveu.
- **Lista:** segue as mesmas categorias. Toque no que já comprou, e ele vai para o fim, marcado. Em "Outro item" dá para escrever a quantidade junto, como "12 ovos".
- **Falar:** diga ou escreva "acabou o arroz, duas cenouras, comprei leite". O app mostra o que entendeu antes de gravar. Para falar, toque no microfone do teclado. Se ele não abrir, permita o microfone em Configurações → Apps → Gboard → Permissões.
- **Enviar no WhatsApp:** manda a lista como texto comum.

## Seus dados

- Ficam no seu aparelho. O app não envia nada. Se o backup do Android estiver ligado, ele pode guardar uma cópia na sua conta Google.
- Desinstalar o app apaga a lista.
- Quem usava a versão 0.2.3 ou anterior encontra na lista o que estava "Acabando" ou "Acabou".

## Situação

Só para Android, testado em um celular com Android 15. A versão 0.1.0, para Windows, não recebe mais atualizações.

## Para quem programa

Feito em Rust com [Slint](https://slint.dev). Arquivos, decisões e comandos estão no [plano](plano.md). Veja também o [escopo](escopo-app.md) e a [pesquisa](relatorio-pesquisa.md).

## Licença

Copyright © 2027 André Luiz Nicolini. Todos os direitos reservados. O uso é gratuito, mas não é permitido copiar, alterar nem vender. Veja a [licença](LICENSE).

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)
