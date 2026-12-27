# Guia de multijogador online e proxy

O ASSella e o SLSsteam trazem suporte nativo integrado para jogar jogos em multijogador online através de correções multiplayer da comunidade, falsificação de matchmaking do Steamworks, roteamento dinâmico de sockets e emulação dos Epic Online Services (EOS).

Este guia explica como cada componente online funciona, como ativá-los na interface do ASSella, como eles modificam sua configuração por baixo dos panos e como editar o `config.yaml` manualmente com segurança.

::: warning Limitações e compatibilidade importantes
- **Não suportado com o bypass do SLS (no momento em que escrevo):** jogos da **Ubisoft**, jogos com **servidores próprios** (como *Phasmophobia* etc.) e alguns **jogos de Xbox** (como *Grounded 1*, *Grounded 2* etc.) **não** funcionam só com o bypass do SLS — para esses títulos você vai precisar de uma correção do **Online-Fix.me**.
- **Multijogador baseado em mod:** jogos que exigem um mod separado para o multijogador funcionar precisam de configuração extra além das opções integradas do ASSella.
- **Compatibilidade com servidores oficiais:** para jogos jogáveis em servidores oficiais, veja a [Lista de servidores oficiais do Online-Fix.me](https://online-fix.me/games/officialservers/). Embora essa lista seja mantida pelo Online-Fix.me, o ASSella usa o mesmo método base para jogar, então títulos dessa lista podem funcionar com o ASSella também.
:::

::: warning Important Limitations & Compatibility
- **Unsupported with SLS Bypass (at the time of writing):** Games from **Ubisoft**, games with **custom servers** (such as *Phasmophobia*, etc.), and some **Xbox games** (such as *Grounded 1*, *Grounded 2*, etc.) will **not** work with the SLS bypass alone — you will need an **Online-Fix.me** fix for these titles.
- **Mod-Based Multiplayer:** Games that require a separate mod to make multiplayer work need additional setup beyond ASSella's built-in toggles.
- **Official Servers Compatibility:** For games playable on official servers, see the [Online-Fix.me Official Servers List](https://online-fix.me/games/officialservers/). Although this list is maintained by Online-Fix.me, ASSella uses the same underlying method of playing games, meaning titles on this list can work with ASSella as well.
:::

---

## Visão geral: os 3 pilares do modo online

Jogar com correções online em Linux e SteamOS normalmente envolve até três componentes distintos:

| Componente | Tecnologia | Propósito principal | Quando é necessário |
| :--- | :--- | :--- | :--- |
| **SLSonline** | `FakeAppIds` no SLSsteam | Falsifica o AppID do jogo (normalmente para o **Spacewar 480**) | Necessário para qualquer matchmaking de lobby do Steamworks ou convite de amigos. |
| **Proxy Netsock** | `steamnetsock-patch` (`LD_AUDIT`) | Injeta uma biblioteca de roteamento de sockets para o Steam Networking Sockets | Necessário quando o Proton/Wine não consegue estabelecer sockets P2P com AppIDs falsificados. |
| **Proxy EOS** | `eos-proxy` (`EOSSDK-Win64-Shipping.dll`) | Intercepta as chamadas de autenticação dos Epic Online Services | Necessário para jogos com crossplay ou multijogador que dependem dos Epic Online Services. |

<img width="100%" alt="Grade de blocos online do ASSella" src="/images/online_tiles_cropped.png" style="border-radius: 8px; margin: 1.5rem 0;" />

---

## 1. SLSonline (falsificação de FakeAppId)

### Como funciona por baixo
A maioria das correções online do Steam funciona convencendo o cliente do Steam e a API do Steamworks de que você está rodando o **Spacewar** (AppID `480`) ou outro jogo base multiplayer grátis. Como o Steam vê você e seus amigos jogando o mesmo AppID, você pode:
- Descobrir lobbies hospedados por outros jogadores usando a mesma correção.
- Enviar e aceitar convites de jogo de amigos do Steam pelo Overlay.
- Usar o Steam Datagram Relay (SDR) e a comunicação P2P.

O SLSsteam cuida disso no nível do hook do cliente, pela diretiva de configuração `FakeAppIds`. Quando configurado, o SLSsteam intercepta dinamicamente os pedidos de inicialização do jogo e informa o AppID falso ao Steam, ao mesmo tempo em que deixa o jogo carregar seus assets e depots genuínos.

### Como ativar o SLSonline no ASSella

1. Open your **Steam Library** in ASSella and click on the game to open **Game Details**.
2. On the **Info** tab, scroll to the bottom section.
3. Click the **SLSonline** material tile:
   - The tile will highlight in your theme accent color and display **Active**.
   - An **FID** (Fake AppID) input box appears next to the tile, pre-filled with `480` (Spacewar).
4. *(Optional)* **Playing with Online-Fix.me Users & Custom AppIDs:**
   - Games enabled with SLSonline are playable directly with friends using **Online-Fix.me** fixes, as both default to **Spacewar (`480`)**.
   - If a game does **not** use Spacewar (`480`), ask your partner to check their `OnlineFix.ini` file for the `FakeAppId=xxx` entry, and enter that exact `xxx` AppID into the **FID** box in ASSella.
5. Close the dialog or launch the game through Steam.

::: tip SLSonline global
Se quiser que **todos** os seus jogos instalados apareçam como Spacewar automaticamente, sem ativar um por um, vá em **Configurações → SLS** e defina o FakeAppId globalmente (`0: 480`).
:::

---

## 2. Proxy Netsock (`steamnetsock-patch`)

### Por que o Netsock é necessário no Linux e no SteamOS
Jogos modernos do Steam usam com frequência **Steam Networking Sockets** para rede UDP P2P criptografada e confiável.

No Linux e no Proton, quando o AppID de um jogo é falsificado (por exemplo, para `480`), o Steam Networking Sockets pode falhar ao vincular interfaces de socket ou descartar pacotes de handshake por causa de certificados SDR e tickets de app que não batem.

O [steamnetsock-patch](https://github.com/yesyes0649/steamnetsock-patch) (desenvolvido por `yesyes0649`) resolve isso. Ele é compilado como uma biblioteca compartilhada do Linux (`netsock.so`) que se conecta ao linker dinâmico via `LD_AUDIT`. Ele intercepta as chamadas de socket em tempo de execução e garante que os endpoints e o NAT punching conversem pela arquitetura de roteamento do Steam.

### Como ativar o Netsock no ASSella

::: warning Pré-requisitos e aviso sobre anti-cheat
- **O SLSonline precisa estar ativo primeiro**: o Netsock é uma ponte de auditoria para sockets falsificados; ative o SLSonline antes de ligar o Netsock.
- **Aviso sobre anti-cheat**: como o Netsock depende de `LD_AUDIT`, ele **não é compatível** com Easy Anti-Cheat (EAC), BattlEye ou sistemas anti-cheat rígidos de kernel/runtime. Use o Netsock só em títulos peer-to-peer e cooperativos.
:::

1. Em **Detalhes do jogo → aba Info**, confirme que o **SLSonline** está ativo.
2. Clique no bloco **Netsock**.
3. O ASSella mostrará um aviso único de segurança e anti-cheat. Clique em **Sim** para confirmar.
4. O ASSella automaticamente:
   - verifica se existe `netsock.so` localmente (ou baixa a versão mais recente do GitHub);
   - coloca a biblioteca em `~/.config/SLSsteam/tools/netsock/netsock.so`;
   - adiciona a opção de inicialização necessária ao `config.yaml` do SLSsteam.
5. O bloco do Netsock fica ativo.

---

## 3. Proxy EOS (`eos-proxy`)

### O que é o Proxy EOS?
Muitos títulos — mesmo os comprados no Steam — integram os **Epic Online Services** (EOS) para crossplay, serviços de backend do multijogador e gerenciamento de contas.

Ao rodar esses jogos com uma correção online, o jogo tenta se autenticar nos servidores da Epic com um ticket oficial da Epic. Sem uma conta da Epic Games vinculada e a compra do produto, a autenticação falha com erros como *"EOS Login Failed"* ou *"Cannot connect to online services"*.

O [eos-proxy](https://github.com/yesyes0649/eos-proxy) (de `yesyes0649`) é uma biblioteca substituta especializada para `EOSSDK-Win64-Shipping.dll`. Ele intercepta a inicialização, a autenticação e as chamadas de overlay do SDK do EOS, ignorando a vinculação da conta Epic sem deixar de permitir o multijogador peer-to-peer.

### Como o ASSella trata o Proxy EOS

O ASSella tem detecção automática de arquivos e rastreamento de estado:

```
[Genuine Game Files]
   └── EOSSDK-Win64-Shipping.dll (Original)
             │
             ▼ ASSella: "Enable Proxy"
   ├── EOSSDK-Win64-Shipping.yes (Original backed up safely)
   └── EOSSDK-Win64-Shipping.dll (Patched proxy DLL active)
```

1. **Detecção automática**: ao abrir **Detalhes do jogo**, o ASSella procura `EOSSDK-Win64-Shipping.dll` no diretório do jogo. Se encontrar, o bloco **EOS Proxy** aparece automaticamente na grade de baixo.
2. **Backups seguros**: ao ativar, a DLL original é renomeada com a extensão `.yes` (`EOSSDK-Win64-Shipping.yes`) e a DLL do proxy é colocada no lugar.
3. **Restauração**: clicar em **Remover proxy** apaga o proxy e renomeia o backup `.yes` de volta para `.dll`.
4. **Detecção de atualização do jogo (estado "obsoleto")**: se o jogo atualizar e o Steam sobrescrever o proxy com uma DLL original, o ASSella detecta a diferença de hash e marca o botão em âmbar (**Reaplicar proxy**). Clicar nele reaplica a correção com um clique.

---

## 4. Configuração combinada: Netsock + Proxy EOS

Jogos cooperativos modernos de Unreal Engine 4/5 e lançamentos multiplataforma usam com frequência **os dois** sistemas:
- Epic Online Services para matchmaking de lobbies e autenticação.
- Steam Networking Sockets para o tráfego dos servidores do jogo.

No ASSella, você pode ativar os dois ao mesmo tempo. Quando ambos estão disponíveis e o SLSonline está ativo, Detalhes do jogo organiza os controles em uma grade intuitiva 2x2:

<img width="100%" alt="Diálogo de Detalhes do jogo do ASSella com a configuração online completa" src="/images/online_game_details.png" style="border-radius: 8px; margin: 1.5rem 0;" />

### Ordem recomendada de configuração:
1. Ative o **SLSonline** (confirme que o FID é `480`).
2. Ative o **EOS Proxy** (se o bloco aparecer para o seu jogo).
3. Ative o **Netsock** (aceite o diálogo de compatibilidade).
4. Inicie o jogo pelo Steam.

---

## 5. Que edições acontecem no `config.yaml` do SLSsteam?

Ao alternar esses recursos no ASSella, o aplicativo modifica `~/.config/SLSsteam/config.yaml` com gravações atômicas seguras. Veja o que é adicionado:

### Modificação do SLSonline (`FakeAppIds`)
```yaml
FakeAppIds:
  1245620: 480  # ELDEN RING -> Spacewar
```

### Modificação do Netsock (`LaunchOptions`)
```yaml
LaunchOptions:
  1245620: "env LD_AUDIT=\"/home/<user>/.config/SLSsteam/tools/netsock/netsock.so\" %command%"
```

*(Nota: em ambientes com Steam instalado via Flatpak, o caminho é mapeado automaticamente para o diretório do SLS no runtime do Flatpak).*

### Modificação do Proxy EOS
O Proxy EOS altera diretamente os arquivos do jogo dentro de `{game_directory}` e não adiciona entradas ao `config.yaml`.

---

## 6. Guia de edição manual: `config.yaml` do SLSsteam

Se preferir editar `~/.config/SLSsteam/config.yaml` manualmente ou quiser inspecionar sua configuração, você pode fazer isso direto com qualquer editor de texto.

::: tip Recarga instantânea
O SLSsteam monitora o `config.yaml` e recarrega a configuração automaticamente. Assim que você salvar as mudanças no editor, elas já valem!
:::

Para abrir e editar sua configuração:
- No ASSella: vá em **Configurações → Ferramentas → Abrir configuração** para abrir o `config.yaml` direto no editor de texto padrão do sistema.
- Ou abra `~/.config/SLSsteam/config.yaml` em qualquer editor de texto que você tenha (Kate, Gedit, VS Code, nano etc.), faça suas edições e salve.

::: danger If You Encounter Config Errors
If you make a formatting mistake, experience YAML syntax errors, or SLSsteam acts unexpectedly:
1. Open **ASSella → Settings → Tools** and run the **Config Fixer** to automatically repair structure, indentation, and missing sections.
2. You can also revert to an automatic timestamped backup at any time via **Settings → Health → Restore Config Backup**.
:::

### Estrutura do arquivo de configuração

Um arquivo de configuração padrão do SLSsteam, com jogos, chaves de descriptografia e correções online, se parece com isto:

```yaml
# ~/.config/SLSsteam/config.yaml

# Interruptores gerais
Plugins: yes
LogLevels: 0x2
API: yes

# App IDs desbloqueados
AdditionalApps:
  - 1245620  # Jogo base (ex.: ELDEN RING)
  - 2778580  # AppID da DLC (Shadow of the Erdtree)

# IDs de depots baixáveis (AppIDs pais NUNCA devem estar nesta lista!)
AdditionalDepots:
  - 1245621
  - 1245624
  - 2778581

# Chaves de descriptografia de depot com 64 caracteres
DecryptionKeys:
  1245621: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef
  2778581: fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210

# Falsificação da correção online
FakeAppIds:
  1245620: 480  # ELDEN RING -> Spacewar

# Sobrescritas do ambiente de execução
LaunchOptions:
  1245620: "env LD_AUDIT=\"/home/<user>/.config/SLSsteam/tools/netsock/netsock.so\" %command%"
```

### Regras e invariantes rígidas da configuração

1. **`AdditionalDepots` vs `AdditionalApps`**:
   - AppIDs pais/base **NUNCA** devem ficar em `AdditionalDepots`.
   - Em `AdditionalDepots` só entram IDs de depots de conteúdo e IDs de download de build.
   - Colocar um AppID base em `AdditionalDepots` causa loops na resolução de manifestos do cliente do Steam.
2. **Formato de `DecryptionKeys`**:
   - As chaves de descriptografia precisam ser strings hexadecimais válidas de 64 caracteres.
   - Não coloque aspas nas chaves hex nem espaços no final.
3. **Proteção do Modo somente DLC**:
   - Em jogos somente DLC, **nunca** adicione o AppID do jogo base a `AdditionalApps`. Só os AppIDs das DLCs devem estar listados.
4. **Indentação YAML**:
   - O SLSsteam usa indentação padrão de 2 espaços. Nunca use tabulações.

---

## 7. Solução de problemas e perguntas frequentes

### "Failed to connect to lobby" or "No games found"
- **AppID / Online-Fix.me Compatibility**: Games enabled with ASSella's SLSonline are playable with players using **Online-Fix.me** fixes because both use **Spacewar (`480`)** by default. If your game does not use Spacewar, ask your partner to open their `OnlineFix.ini` file and check `FakeAppId=xxx` — then enter that exact `xxx` value in your **FID** field in ASSella so you both land in the same matchmaking lobby.

### O jogo fecha na hora ao iniciar com o Netsock ativo
- O jogo provavelmente tem anti-cheat (EAC, BattlEye ou verificações de integridade próprias) que bloqueia `LD_AUDIT`.
- Abra **Detalhes do jogo**, clique em **Netsock** para desativar e reinicie o Steam.

### "EOS Login Failed" depois de uma atualização do jogo
- A atualização do jogo sobrescreveu o `EOSSDK-Win64-Shipping.dll` modificado com um binário original.
- Abra o ASSella, abra **Detalhes do jogo** e clique no botão âmbar **Reaplicar proxy**.

### Compatibilidade com Steam via Flatpak
- O ASSella detecta automaticamente o Steam via Flatpak (`~/.var/app/com.valvesoftware.Steam`) e sincroniza o `netsock.so` para dentro do ambiente sandbox do Flatpak, para que o `LaunchOptions` resolva corretamente tanto em caminhos do host quanto do contêiner.
