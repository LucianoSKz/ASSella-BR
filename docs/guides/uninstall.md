# Desinstalar um jogo

Abra o jogo ([Detalhes do jogo](/game-details)) → aba **Info** → **Desinstalar**. Você tem duas opções: **Padrão** e **Avançado**.

## Desinstalação padrão

A opção rápida e segura. Ela remove:

- a **pasta do jogo**,
- o **manifesto do app** do Steam (`appmanifest_<appid>.acf`), para o Steam esquecer a instalação,
- as entradas do jogo na **configuração** do SLSsteam (apps, depots, chaves, Fake AppID, opções de inicialização, tokens). Isso é pulado para depots compartilhados com outros jogos.
- nos jogos AT0-M, a entrada dele na biblioteca do AT0-M.

Ela **mantém** o prefixo do Proton (saves do Windows) e os saves do Steam Cloud, para que uma reinstalação depois continue de onde você parou.

Para um jogo em modo **somente DLC**, o Padrão remove apenas as DLCs adicionadas e deixa o jogo base intacto.

## Desinstalação avançada

![Desinstalação avançada](/images/guide/uninstall-advanced.png)

Escolha exatamente o que sai:

| Opção | O que faz |
| :--- | :--- |
| **Eu comprei o jogo** | Mantém os arquivos, os saves e o prefixo. Remove apenas a integração do ASSella com o SLSsteam (entradas de configuração, tokens, proxy EOS, Goldberg), para o jogo rodar como uma compra normal do Steam. Use depois de comprar um jogo que você vinha jogando. |
| **Remover prefixo do Proton (tem saves do Windows)** | Também apaga `compatdata/<appid>`: o ambiente Windows do jogo, incluindo os saves guardados em *Documentos* / *AppData*. |
| **Remover saves locais do Steam Cloud** | Também apaga sua cópia local dos saves do Steam Cloud do jogo, em `userdata`. |

Depois clique em **Confirmar desinstalação**. O ASSella lista exatamente o que será apagado antes de fazer qualquer coisa.

## Jeito ASSella vs. jeito AT0-M

- **Jogos do ASSella:** o próprio ASSella apaga os arquivos.
- **Jogos AT0-M:** o ASSella remove os arquivos e as entradas de configuração. O Steam então vê o jogo como não instalado e não o baixa de novo.

::: warning Saves
Saves apagados não podem ser recuperados. Se for possível que você volte a jogar, deixe as opções de prefixo e de saves da nuvem desmarcadas.
:::
