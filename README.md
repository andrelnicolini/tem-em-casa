# Tem em Casa

App simples para saber o que tem em casa e o que falta comprar. Sem contar quantidades, sem cadastro e sem internet.

![As telas do Tem em Casa no celular](imagens/celular.png)

## Como instalar no celular

Precisa de um celular com Android 8 ou mais novo, de 64 bits.

1. No celular, baixe o arquivo `.apk` na página de [versões](https://github.com/andrelnicolini/tem-em-casa/releases).
2. Abra o arquivo e toque em "Instalar". O Android pede permissão para instalar fora da loja e pode avisar que não conhece o app.
3. Para atualizar, instale a versão nova por cima. Os dados continuam.

## Como usar

- **Primeiro uso:** toque nos produtos que você usa e depois em "Montar minha casa".
- **Casa:** toque em Tem, Acabando ou Acabou para mudar a situação. Toque no nome para corrigir ou tirar o produto.
- **Comprar:** o que está acabando ou acabou entra sozinho na lista, separado pelas seções do mercado. Marque o que comprou, e o produto volta a "Tem".
- **Buscar:** o app já conhece cerca de 600 produtos. Escreva o começo do nome e toque em "Pôr em casa". Se não achar, ele aceita o nome que você escreveu.
- **Falar:** diga ou escreva "acabou o arroz, comprei leite". O app mostra o que entendeu antes de gravar. Para falar, toque no microfone do teclado. Se ele não abrir, permita o microfone em Configurações → Apps → Gboard → Permissões.
- **Conferir a casa:** o app pergunta um produto por vez, começando pelos que estão há mais tempo sem conferir.
- **Enviar no WhatsApp:** manda a lista como texto comum.

## Seus dados

- Ficam no seu aparelho. O app não envia nada. Se o backup do Android estiver ligado, ele pode guardar uma cópia na sua conta Google.
- Desinstalar o app apaga os dados. Guarde uma cópia antes.
- Para guardar ou levar para outro aparelho, use "Cópia da casa", na tela Sobre.

## Situação

Só para Android, testado em um celular com Android 15. A versão 0.1.0, para Windows, não recebe mais atualizações.

## Para quem programa

Feito em Rust com [Slint](https://slint.dev). Arquivos, decisões e comandos estão no [plano](plano.md). Veja também o [escopo](escopo-app.md) e a [pesquisa](relatorio-pesquisa.md).

## Licença

Copyright © 2027 André Luiz Nicolini. Todos os direitos reservados. O uso é gratuito, mas não é permitido copiar, alterar nem vender. Veja a [licença](LICENSE).

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)
