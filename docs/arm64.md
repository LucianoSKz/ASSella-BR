# ASSella para ARM64 e Armada OS

::: warning Prévia em testes iniciais
O suporte nativo a ARM64 está atualmente em **testes iniciais e desenvolvimento ativo**. Recursos podem ser experimentais, incompletos ou se comportar de forma imprevisível. Espere precisar de alguma resolução manual de problemas enquanto o ecossistema e as ferramentas amadurecem.
:::

::: danger Pré-requisito crítico: preview de release do SLSsteam para ARM64
Para usar o gerenciamento de jogos e a integração nativa com o Steam do ASSella em ARM64, você **precisa** estar usando uma build de **preview de release do SLSsteam para ARM64** (a branch `aarm64` / builds de preview que fornecem `SLSsteam.so` para aarch64).

Binários padrão do SLSsteam para x86 ou releases antigos **não** vão injetar no Steam nativo de ARM64. Sem um preview compatível com ARM64, o ASSella volta com segurança para o Modo Autônomo.
:::

---

## Visão geral

O ASSella fornece builds nativas de ARM 64 bits (`aarch64`) feitas especificamente para dispositivos portáteis ARM modernos rodando **Armada OS** (distribuição imutável de jogos Fedora `bootc`) e outros ambientes Linux ARM64.

O port para ARM64 entrega a mesma interface Material You, os mesmos fluxos de download e os mesmos recursos de gerenciamento de biblioteca do x86, adaptando por baixo dos panos às exigências específicas do hardware portátil ARM e de sistemas imutáveis.

---

## Principais adaptações para portáteis e sistemas

### 1. Runtime .NET 9 embutido
O Armada OS usa um sistema de arquivos raiz imutável (`bootc`), ou seja, o usuário não consegue instalar pacotes facilmente em diretórios do sistema.
- O ASSella embute internamente o runtime **.NET 9** nativo para ARM64.
- Recursos que dependem de .NET funcionam na hora, sem modificações no sistema, sem privilégios de root e sem rodar scripts de instalação manual em caminhos do sistema.

### 2. Suporte estático a FUSE3
Distribuições Linux modernas e sistemas imutáveis não trazem mais o antigo `libfuse.so.2` por padrão.
- AppImages tradicionais falham em imagens modernas com `dlopen(): error loading libfuse.so.2`.
- O AppImage ARM64 é compilado com compatibilidade estática com FUSE3, então roda direto ao clicar duas vezes, sem precisar de pacotes extras de compatibilidade.

### 3. Janela nativa com Gamescope e Wayland
O Armada OS inicia direto em uma sessão Wayland do Gamescope no Modo Jogo e no KDE Plasma no Modo Desktop.
- O ASSella inclui plugins nativos de plataforma de exibição Wayland e XCB.
- Funciona tranquilamente quando iniciado como jogo não-Steam dentro do Modo Jogo do Gamescope, sem depender de uma ponte externa do Xwayland.

### 4. Escala fracionária e ajuste à tela em portáteis
Telas de portáteis ARM64 costumam ser 720p ou 800p com escala fracionária de 125%–150%.
- A geometria da janela detecta dinamicamente os limites da tela disponível e ajusta as dimensões para caber nela.
- Barras de ação, barras laterais e botões de diálogo continuam acessíveis, sem ficar cortados fora da tela.

### 5. Detecção nativa do Steam para ARM64
O Steam em Linux ARM64 fica em diretórios de runtime específicos de ARM:
- O ASSella resolve e conecta automaticamente ao Steam ARM nativo em `~/.local/share/Steam/steamrtarm64`.
- A descoberta de manifestos e a verificação de versão do cliente inspecionam nativamente as estruturas de manifesto de ARM64.

---

## Lista de requisitos

Antes de testar o ASSella em ARM64, confirme que seu ambiente atende a estes requisitos:

- [x] **Portátil ARM de 64 bits**: com SoC ARM64 (aarch64).
- [x] **Sistema suportado**: Armada OS ou distribuição Linux ARM64 compatível.
- [x] **Cliente Steam nativo para ARM**: Steam nativo instalado em `~/.local/share/Steam/steamrtarm64/steam`.
- [x] **Preview do SLSsteam para ARM64**: build de preview do `SLSsteam.so` para ARM64 instalado em `~/.local/share/SLSsteam/SLSsteam.so`.
- [x] **Chave de API do Hubcap Manifest**: conta do Discord conectada e chave de API do Hubcap ativa (veja o [Guia de instalação](/install)).

---

## Como rodar

### Passo 1: Baixe a prévia do AppImage ARM64
Pegue o binário de preview mais recente (`ASSella-arm64.AppImage`) para o seu dispositivo ARM64.

### Passo 2: Dê permissão de execução
Abra o terminal no Modo Desktop e torne o AppImage executável:

```bash
chmod +x ASSella-arm64.AppImage
```

### Passo 3: Inicie no Modo Desktop
Você pode abrir o ASSella direto pelo terminal ou pelo gerenciador de arquivos:

```bash
./ASSella-arm64.AppImage
```

### Passo 4: (Opcional) Adicione ao Steam para o Modo Jogo
Para abrir o ASSella direto da interface de jogo do portátil:
1. Abra o Steam no Modo Desktop.
2. Selecione **Jogos** $\rightarrow$ **Adicionar um jogo não-Steam à minha biblioteca...**
3. Navegue até `ASSella-arm64.AppImage` e selecione-o.
4. Volte ao Modo Jogo / Gamescope e inicie o ASSella quando quiser.

---

## Status atual e feedback

Como o jogo em Linux ARM64 é um espaço em evolução ativa, alguns recursos podem mudar entre releases. Se você encontrar problemas, comportamentos inesperados ou falhas visuais no seu hardware portátil, compartilhar seus testes e logs ajuda a estabilizar a experiência para todos.
