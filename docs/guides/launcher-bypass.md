# Bypass do launcher

Alguns jogos iniciam primeiro um **launcher** separado (o launcher da publisher, uma janela de "Jogar", um login de conta). Esses launchers muitas vezes quebram com o SLSsteam, ou simplesmente atrapalham. O **Bypass do launcher** faz o Steam iniciar o programa real do jogo diretamente, pulando o launcher.

::: danger Isso exige um crack
Pular o launcher só funciona se o jogo rodar sem ele. Muitos launchers cuidam de DRM ou de login online, então o `.exe` do próprio jogo se recusa a iniciar sem eles. Nesse caso, o bypass só funciona se o executável do jogo estiver **crackeado** (modificado para rodar sem o launcher/DRM). O ASSella não fornece cracks. Burlar DRM é ilegal em muitos países, então confira as regras do seu país.
:::

## Como configurar

1. Abra o jogo ([Detalhes do jogo](/game-details)) → aba **Info**.
2. Em **Online**, clique em **Bypass**.
3. Escolha o executável real do jogo. Os **executáveis da raiz** (na pasta principal do jogo) normalmente são o certo; os launchers costumam ficar em uma subpasta.

   ![Seletor de bypass do launcher](/images/guide/bypass-picker.png)

4. Clique em **Selecionar** e inicie o jogo pelo Steam como de costume.

Para trocar ou remover, clique em **Bypass** de novo: escolha outro arquivo ou use **Limpar bypass**.

## O que acontece por baixo

O ASSella adiciona uma **opção de inicialização** do jogo ao `config.yaml` do SLSsteam. Quando o Steam inicia o jogo, essa opção troca o launcher pelo programa que você escolheu. Funciona igual em jogos do Proton (Windows) e nativos. Nada na pasta do jogo é alterado, então limpar o bypass desfaz tudo por completo.

## Coisas para saber

- **Bypass e Netsock não podem ficar ligados juntos.** Os dois usam as opções de inicialização do jogo; desligue um antes de usar o outro.
- Funciona em jogos do ASSella e do AT0-M.
- Se o jogo mostrar tela preta ou fechar na hora, provavelmente você escolheu o arquivo errado, ou o jogo precisa do launcher (veja o aviso acima). Tente outro executável ou limpe o bypass.
