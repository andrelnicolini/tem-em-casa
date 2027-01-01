# Tem em Casa

App simples para saber o que tem em casa e o que falta comprar. Sem contar quantidades, sem cadastro e sem internet.

![As telas do Tem em Casa no celular](imagens/celular.png)

## Como instalar no Windows

1. Baixe o arquivo `.msi` na página de [versões](https://github.com/andrelnicolini/tem-em-casa/releases).
2. Abra o arquivo e siga a tela. Não precisa de senha de administrador.
3. O Windows pode avisar que não reconhece o app, porque ele ainda não tem assinatura digital paga.

## Como usar

- **Primeiro uso:** toque nos produtos que você usa e depois em "Montar minha casa".
- **Casa:** toque em Tem, Acabando ou Acabou para mudar a situação. Toque no nome para corrigir ou tirar o produto.
- **Comprar:** o que está acabando ou acabou entra sozinho na lista. Marque o que comprou, e o produto volta a "Tem".
- **Falar:** diga ou escreva "acabou o arroz, comprei leite". O app mostra o que entendeu antes de gravar. No Windows, aperte a tecla Windows + H para falar.
- **Fazer a ronda:** o app pergunta um produto por vez, começando pelos que estão há mais tempo sem conferir.
- **Enviar no WhatsApp:** manda a lista como texto comum.

## Seus dados

- Ficam só no seu aparelho. No Windows, em `%APPDATA%\Tem em Casa`.
- Continuam lá se você desinstalar o app. Para apagar tudo, apague essa pasta.
- Para guardar ou levar para outro aparelho, use "Guardar ou restaurar cópia", no fim da tela Casa.

## Situação

Versão 0.1.0. Testada no Windows 11 de 64 bits. A versão para Android já é gerada pelo mesmo código, mas ainda não foi testada em um aparelho.

## Para quem programa

Feito em Rust com [Slint](https://slint.dev). Arquivos, decisões e comandos estão no [plano](plano.md). Veja também o [escopo](escopo-app.md) e a [pesquisa](relatorio-pesquisa.md).

## Licença

Copyright © 2027 André Luiz Nicolini. Todos os direitos reservados. O uso é gratuito, mas não é permitido copiar, alterar nem vender. Veja a [licença](LICENSE).

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)
