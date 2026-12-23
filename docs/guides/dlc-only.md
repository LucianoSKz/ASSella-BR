# Modo somente DLC

O **Modo somente DLC** foi feito para jogos em que você já possui o jogo base legitimamente no Steam (ou o tem instalado pelo Steam) e quer apenas adicionar, baixar ou desbloquear DLCs — sem baixar o jogo base de novo e sem mexer na sua instalação existente do Steam.

O ASSella permite gerenciar DLCs de duas formas: pelo **AT0-M** (Steam nativo) ou pelo **ASSella** (o downloader embutido).

---

## Resumo: duas formas de lidar com DLCs

| Recurso | **Modo AT0-M** (Steam nativo) | **Modo ASSella** (download interno) |
| :--- | :--- | :--- |
| **Quem baixa os arquivos** | O cliente do Steam diretamente | O downloader interno do ASSella |
| **DLCs sem depot (somente licença)** | Ativação instantânea (download de 0 KB) | Ativados na configuração (download de 0 KB) |
| **DLCs com depot** | O Steam baixa e atualiza o conteúdo da DLC | O ASSella baixa os arquivos da DLC para a pasta do jogo |
| **Manifesto do jogo base (`.acf`)** | Intocado; gerenciado inteiramente pelo Steam | Intocado; gerenciado inteiramente pelo Steam |
| **Ideal para** | A maioria dos jogos; integração automática com o Steam | Jogos com mods, configurações offline ou builds específicas |

::: tip Padrão configurável
Você pode escolher como o ASSella trata downloads de DLC por padrão em **Configurações → at0-m → Geral → Comportamento de download somente DLC**:
- **Iniciar nativo (at0-m)**: registra as DLCs automaticamente no Steam.
- **Iniciar ASSella**: baixa automaticamente pelo ASSella.
- **Perguntar sempre**: pergunta a você a cada vez.
:::

---

## Entendendo os tipos de DLC: com depot e sem depot

As DLCs do Steam se dividem em duas categorias técnicas:

### 1. DLCs com depot (arquivos de verdade para baixar)
São expansões, novos mapas, texturas em alta resolução ou campanhas separadas (por exemplo, *Elden Ring: Shadow of the Erdtree* ou *Cyberpunk 2077: Phantom Liberty*). Elas têm depots dedicados no Steam, com arquivos baixáveis, e exigem chaves de descriptografia AES.
- **No modo AT0-M**: o Steam baixa esses arquivos do CDN do Steam depois que são registrados.
- **No modo ASSella**: o ASSella baixa os arquivos direto para a pasta do jogo.

### 2. DLCs sem depot / somente licença (desbloqueio instantâneo)
Muitos jogos modernos — especialmente jogos de luta, RPGs, esportes e serviços contínuos — incluem todos os recursos das DLCs (personagens, roupas, armas, trilhas sonoras) nas atualizações normais do jogo base. A DLC em si é apenas um token de licença (0 KB ou um pequeno depot stub).
- **Não é preciso baixar nada!** Assim que o direito é gravado no SLSsteam, o motor do jogo consulta o Steamworks (`ISteamApps::BIsSubscribedApp`), valida a licença e desbloqueia o conteúdo na hora, ao iniciar o jogo.

---

## O limite de 64+ DLCs e o `DlcData`

O Steam e o Steamworks têm uma arquitetura em que passar licenças de DLC demais (normalmente **64 ou mais**) pelas tabelas padrão de licenças de app (`AdditionalApps`) pode bater em um limite rígido ou fazer o jogo travar ao iniciar. Jogos com catálogos enormes de cosméticos ou músicas (como *The Sims 4*, *Dead or Alive*, *Payday 2*, *Rocksmith* ou *Train Simulator*) passam desse limite facilmente.

Para resolver isso, o SLSsteam oferece uma seção dedicada **`DlcData`** no `config.yaml`.

### O que o `DlcData` faz
Em vez de expor dezenas ou centenas de AppIDs de DLC globalmente na lista geral de apps do Steam, o `DlcData` vincula as DLCs diretamente ao AppID do jogo pai:

```yaml
DlcData:
  1234560:
    1234561: "Costume Pack 1"
    1234562: "Costume Pack 2"
    # ... hundreds of DLCs bypass the limit safely
```

O SLSsteam intercepta as chamadas da API do Steamworks (por exemplo `BIsSubscribedApp` e `GetDLCDataByIndex`) para informar diretamente que toda entrada do `DlcData` é sua e está instalada para aquele jogo.

### Como o ASSella lida com o limite de 64 DLCs
O ASSella automatiza esse roteamento sem esforço:
- **Menos de 64 DLCs (< 64)**: gravadas em `AdditionalApps`.
- **64 ou mais DLCs (≥ 64)**: roteadas automaticamente para o `DlcData` para contornar o limite do Steam.

#### O diálogo de alerta de muitas DLCs
Quando o ASSella detecta um jogo seu com 64 ou mais DLCs sem depot, ele exibe o aviso **Grande quantidade de DLCs detectada** com duas opções:

1. **Adicionar tudo ao DlcData (Recomendado)**: grava todas as DLCs no `DlcData` com um clique, desbloqueando tudo na hora sem bater no teto de 64 DLCs do Steam.
2. **Seleção manual**: abre uma lista pesquisável onde você escolhe DLCs específicas. Um selo de status dinâmico mostra se a seleção atual será salva em `AdditionalApps` (< 64) ou em `DlcData` (≥ 64).

#### Ferramenta manual em Detalhes do jogo
Se as DLCs desbloqueadas não aparecerem em um jogo específico ou se você quiser ajustar o modo de armazenamento na mão, vá em **[Detalhes do jogo](/game-details) → aba Ferramentas → Ferramentas experimentais de DLC**:
- Clique em **Mover DLC para o DlcData (Avançado)** para escanear todas as DLCs encontradas e guardá-las em `DlcData`.
- Clique em **Reverter DLC do DlcData (Avançado)** para limpá-las, se não precisar mais.

---

## Como usar o Modo somente DLC no AT0-M (Steam nativo)

1. **Procure o jogo** na barra de pesquisa do ASSella ou selecione o jogo que você possui na aba **Biblioteca**.
2. Se for solicitado, selecione **Steam (AT0-M)** como método de download.
3. Conforme os tipos de DLC encontrados:
   - **Se existirem DLCs com depot**: abre o diálogo **Configuração de DLC do AT0-M**. Os depots do jogo base e as DLCs já suas ficam acinzentados. Os depots de DLCs que você não tem vêm pré-selecionados. Confira a seleção e clique em **Salvar**.
   - **Se existirem só DLCs sem depot**: o ASSella informa que nenhum download de arquivo é necessário. Se o jogo tiver ≥ 64 DLCs, o alerta de muitas DLCs deixa você escolher **Adicionar tudo ao DlcData** ou **Seleção manual**.
4. O ASSella grava os AppIDs e as chaves das DLCs no `config.yaml` e atualiza o banco de dados interno.
5. Se o Steam estiver aberto, reinicie-o ou inicie o jogo direto. Nas DLCs com depot, o Steam baixa os arquivos de conteúdo; nas DLCs sem depot, o conteúdo é desbloqueado imediatamente no jogo.

---

## Como usar o Modo somente DLC no ASSella (download interno)

1. Encontre o jogo no ASSella e escolha **ASSella** no diálogo de método de download.
2. Abre o diálogo de **Seleção de depots** com o modo somente DLC ativo:
   - Os arquivos do jogo base e os depots do motor ficam ocultos/bloqueados.
   - Só os depots de conteúdo de DLC baixáveis são listados.
3. Marque as DLCs e os depots de idioma que você quer instalar.
4. Escolha a pasta da biblioteca do Steam onde o jogo base está instalado.
5. Clique em **Baixar**. O ASSella baixa os arquivos direto para o diretório do jogo sem tocar no manifesto `.acf` do jogo base no Steam.

---

## Invariantes e segurança por trás

Para não corromper sua biblioteca legítima do Steam nem quebrar o funcionamento nativo dele, o ASSella aplica invariantes rígidos no modo somente DLC:

1. **O AppID base NUNCA entra em `AdditionalApps` ou `AdditionalDepots`**:
   Como você já possui o jogo base no Steam, colocar o AppID base nas tabelas de emulação do SLSsteam atrapalharia seus saves na nuvem, a contagem de horas e o compartilhamento familiar. O ASSella retira rigorosamente o AppID pai dessas seções no modo somente DLC.
2. **Sem sobrescrever o `.acf` do jogo base**:
   O ASSella nunca substitui nem apaga o manifesto `.acf` do jogo base no Steam.
3. **Desinstalação segura**:
   Desinstalar um jogo em modo somente DLC pelo ASSella remove apenas os arquivos de DLC injetados e as entradas de configuração — **nunca** apaga sua instalação do jogo base nem seus arquivos de save.

---

## Solução de problemas

::: details As DLCs desbloqueadas não aparecem no jogo
1. **Reinicie o Steam**: o Steam só relê os tickets de plugin e os direitos dos jogos quando o jogo inicia.
2. **Verifique o limite de 64 DLCs**: se o jogo tem dezenas de DLCs, abra **[Detalhes do jogo](/game-details) → Ferramentas** e clique em **Mover DLC para o DlcData (Avançado)**.
3. **Verifique os plugins do AT0-M**: confirme que **SpaceBunny** e **Styx** estão instalados e atualizados em **Configurações → at0-m → Gerenciar plugins**.
:::

::: details O Steam mostra "Atualização na fila" ou "Depot sem chave"
Isso acontece quando um depot foi registrado sem uma chave de descriptografia AES válida. Abra **[Detalhes do jogo](/game-details) → aba Depots** e clique em **Obter chaves novamente** para puxar as chaves mais recentes do Hubcap, ou desmarque o depot sem chave no modo **Editar**.
:::

::: details Alternar entre ASSella e AT0-M nas DLCs
Nos **[Detalhes do jogo](/game-details) → aba Info** do jogo, use **Mover para o AT0-M** ou **Mover para o ASSella**. O ASSella faz uma revisão prévia e ajusta a configuração com segurança sem prejudicar os arquivos do jogo base.
:::
