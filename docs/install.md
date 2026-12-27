# Guia de instalação do ASSella

Leia as instruções com atenção antes de começar!

::: warning Have a USB Keyboard Ready (SteamOS / Game Mode)
It is strongly recommended to have a **USB keyboard plugged in** during setup. The installation can occasionally get stuck on the **SteamOS Game Mode** boot/loading screen, and you will need a physical keyboard to open a TTY and escape from it using our **[Game Mode Boot Loop Fix (TTY Recovery Guide)](/recovery-tty)**.
:::

::: tip Already using ACCELA or previously ran the Into the Wired (ETW) installation script?
You can skip the Headcrab reset and setup steps and go directly to **[Step 5 — Install ASSella](#_5-install-assella)** to replace ACCELA with ASSella.

::: tip Já usa o ACCELA ou já rodou o script de instalação do Into the Wired (ETW)?
Você pode pular as etapas de reset e instalação do Headcrab e ir direto ao **[Passo 5 — Instalar o ASSella](#_5-install-assella)** para substituir o ACCELA pelo ASSella.

- **Quer instalar o Headcrab ou resolver problemas com ele?** Comece pelo [Passo 3 — Restaurar o Steam ao original](#_3-reset-steam-to-vanilla) e depois siga as próximas etapas.
- **Só quer substituir o ACCELA pelo ASSella?** Vá direto ao Passo 5.
:::

---

## 1. Obtenha sua chave de API do Hubcap Manifest {#_1-get-your-hubcap-manifest-api-key}

Antes de usar o ASSella para baixar jogos, você precisa obter sua **chave de API do Hubcap Manifest**. O ASSella depende bastante dessa API, então conclua esta etapa primeiro.

### Passo 1: Conecte sua conta do Discord

1. Acesse [hubcapmanifest.com](https://hubcapmanifest.com/).
2. Clique em **Continue to Discord** e siga as instruções para conectar sua conta.

::: warning Discord verificado é obrigatório
Você precisa de uma conta do Discord verificada com pelo menos 24 horas de existência. Esse requisito ajuda a evitar golpistas e abusos.
:::

::: details Com dificuldade para acessar o site?
Se o site não abrir, tente trocar de provedor de DNS (como Cloudflare `1.1.1.1` ou Google `8.8.8.8`) e acesse novamente.
:::

### Passo 2: Gere sua chave de API

1. Volte ao [site do Hubcap Manifest](https://hubcapmanifest.com/).
2. Clique no botão **API** no canto superior direito.
3. Clique em **Generate Key**.
4. Sua chave de API do Hubcap Manifest já deve estar disponível.

::: danger Guarde sua chave de API com segurança
Trate-a como uma senha e nunca compartilhe publicamente nem inclua em capturas de tela. Você vai precisar desta chave ao configurar o ASSella.
:::

::: details Quero um tutorial com imagens

#### Passo 1: Acesse o Hubcap e clique em Continue to Discord
Acesse [hubcapmanifest.com](https://hubcapmanifest.com/) e clique no botão **Continue to Discord**.

<img src="/images/hubcap/site_1.png" alt="Hubcap - Continue to Discord" style="border-radius: 8px; margin: 0.8rem 0; max-width: 100%;" />

#### Passo 2: Autorize sua conta do Discord
Autorize o aplicativo Hubcap Web Login a vincular sua conta verificada do Discord.

<img src="/images/hubcap/site_2.png" alt="Tela de autorização do Discord" style="border-radius: 8px; margin: 0.8rem 0; max-width: 100%;" />

#### Passo 3: Clique em API na barra de navegação
Depois de entrar, clique no link **API** na barra superior.

<img src="/images/hubcap/site_3.png" alt="Navegação do Hubcap - clique em API" style="border-radius: 8px; margin: 0.8rem 0; max-width: 100%;" />

#### Passo 4: Clique em Generate Key
Na aba **My Key**, clique no botão **Generate Key**.

<img src="/images/hubcap/site_4.png" alt="Acesso à API do Hubcap - Generate Key" style="border-radius: 8px; margin: 0.8rem 0; max-width: 100%;" />

#### Passo 5: Copie a chave gerada
Copie sua chave clicando no ícone de copiar ao lado do campo da chave.

<img src="/images/hubcap/site_5.png" alt="Hubcap - copiar a chave de API" style="border-radius: 8px; margin: 0.8rem 0; max-width: 100%;" />

:::

::: details Bônus: onde inserir ou conferir sua chave de API no ASSella

#### Passo 1: Abra as Configurações
Na janela principal do ASSella, clique no ícone de **Configurações** (engrenagem) no canto superior direito.

<img src="/images/hubcap/assella_settings_step1.png" alt="Janela principal do ASSella - ícone de configurações" style="border-radius: 8px; margin: 0.8rem 0; max-width: 100%;" />

#### Passo 2: Cole sua chave de API e verifique a conexão
Na janela de configurações:
1. Localize o campo da chave de API do **Hubcap**.
2. Clique em **Colar** (ou pressione Ctrl+V) para inserir sua chave.
3. Clique em **OK** para salvar. O indicador de status do Hubcap abaixo vai refletir o estado da sua conexão.

<img src="/images/hubcap/assella_settings_step2.png" alt="Configurações do ASSella - chave de API do Hubcap e status" style="border-radius: 8px; margin: 0.8rem 0; max-width: 100%;" />

:::

---

## 2. Escolha seu caminho de instalação

Antes de continuar, escolha o caminho que se aplica a você:

- **Já tem uma instalação do ACCELA / ETW:** vá direto para o [Passo 5 — Instalar o ASSella](#_5-install-assella). Você não precisa restaurar o Steam nem reinstalar o Headcrab só para substituir o aplicativo.
- **Instalação nova ou problemas com o Headcrab:** continue no Passo 3 abaixo.

---

## 3. Restaure o Steam ao original {#_3-reset-steam-to-vanilla}

Esta etapa é para quem precisa redefinir o Steam antes de reinstalar o Headcrab.

::: tip Preso na tela de carregamento no Modo Jogo?
Se o seu Steam Deck ou PC Linux estiver preso em um loop infinito de carregamento no Modo Jogo e você não conseguir acessar o Modo Desktop, siga o nosso **[Guia de recuperação do loop de boot do Modo Jogo (TTY)](/recovery-tty)** para recuperar o sistema usando um terminal TTY simples.
:::

### Preparação no SteamOS

*Usuários de distribuições Linux comuns podem pular esta subseção.*

1. Abra o **Konsole**.
2. Se o prompt do terminal for parecido com isto:
   ```text
   (1)deck@steamdeck
   ```
   Rode:
   ```bash
   kate ~/.bashrc
   ```
3. Procure esta linha:
   ```bash
   [[ $- != *i* ]] && return
   ```
4. Substitua por:
   ```bash
   if [[ $- != *i* ]]; then
       return
   fi
   ```
5. **Salve o arquivo.**
6. Agora o prompt do Konsole deve ser parecido com:
   ```text
   deck@steamdeck
   ```
   Você já pode continuar.

### Restaurar o Steam

Rode o comando a seguir no Konsole:

```bash
curl -fsSL "https://raw.githubusercontent.com/Deadboy666/h3adcr-b-modul3s/refs/heads/main/reset2vanilla.sh" | bash
```

::: info Observação
Isso restaura o Steam ao estado original. Você não perderá os jogos instalados nem os arquivos da biblioteca.
:::

Quando terminar:
1. Abra o Steam e **espere até carregar completamente**.
2. Isso permite que o Steam reconfigure o bootstrap.
3. Com o Steam carregado, **feche o Steam novamente**.

---

## 4. Instale ou reinstale o Headcrab

Com o Steam fechado, rode o Headcrab no Konsole usando um dos comandos abaixo:

::: code-group

```bash [Opção 1 — Comando principal]
curl -fsSL headcrab.pages.dev | bash
```

```bash [Opção 2 — CDN alternativa]
curl -fsSL "https://cdn.jsdelivr.net/gh/Deadboy666/h3adcr-b@refs/heads/main/headcrab.sh" | bash
```

:::

Deixe a instalação terminar. Agora você pode seguir para o Passo 5 para instalar o ASSella.

---

## 5. Instale o ASSella {#_5-install-assella}

Releases deste fork: **[ASSella-BR no GitHub Releases](https://github.com/LucianoSKz/ASSella-BR/releases)**

### AppImage (qualquer distro)

**Opção A (recomendada) — instalador em uma linha** (baixa e instala o ASSella-BR com a tradução pt-BR):

```bash
curl -fsSL https://raw.githubusercontent.com/LucianoSKz/ASSella-BR/main/install.sh | bash
```

**Opção B — AppImage manual:**

```bash
# Baixe o ASSella.AppImage em https://github.com/LucianoSKz/ASSella-BR/releases
chmod +x ASSella.AppImage
./ASSella.AppImage
```

### Arch Linux (pacman)

**Opção A (recomendada) — instalador em uma linha**:

```bash
curl -fsSL https://raw.githubusercontent.com/LucianoSKz/ASSella-BR/main/install_arch.sh | bash
```

Em um terminal, o instalador abre o mesmo assistente do AppImage: animação do logo, status do sistema, passo do Headcrab (SLSsteam) e escolha entre a versão **Estável** e a **Beta**. Ele adiciona o repositório `[assella]` ao `/etc/pacman.conf` e instala o pacote.

Flags opcionais:

```bash
# pula o assistente e usa o repositório já configurado (ou o estável)
curl -fsSL https://raw.githubusercontent.com/LucianoSKz/ASSella-BR/main/install_arch.sh | bash -s -- --yes

# fixa o canal
curl -fsSL https://raw.githubusercontent.com/LucianoSKz/ASSella-BR/main/install_arch.sh | bash -s -- --stable
curl -fsSL https://raw.githubusercontent.com/LucianoSKz/ASSella-BR/main/install_arch.sh | bash -s -- --beta
```

**Opção B — adicionar o repositório pacman manualmente:**

Inclua no `/etc/pacman.conf` (usando `arch-repo` para a versão estável ou `arch-repo-beta` para a beta):

```ini
[assella]
SigLevel = Optional TrustAll
Server = https://github.com/LucianoSKz/ASSella-BR/releases/download/arch-repo
```

Depois instale ou atualize:

```bash
sudo pacman -Sy assella
```

**Opção C — pacote avulso:**

Baixe o `assella-<versão>-1-x86_64.pkg.tar.zst` na [página de releases](https://github.com/LucianoSKz/ASSella-BR/releases) e instale:

```bash
sudo pacman -U assella-<versão>-1-x86_64.pkg.tar.zst
```

O pacote Arch instala (pacote nativo, sem AppImage/FUSE):

- `/usr/lib/assella/.venv` e `/usr/lib/assella/src` — runtime Python 3.13 e o aplicativo
- `/usr/bin/assella` — comando `assella`
- `/usr/share/icons/hicolor/256x256/apps/assella.png` e `/usr/share/icons/hicolor/scalable/apps/assella.svg` — ícones
- `/usr/share/applications/assella.desktop` — atalho no menu do sistema

::: tip Escolha apenas um método
O instalador AppImage cria um atalho do usuário em `~/.local/share/applications/assella.desktop`, que tem prioridade sobre o atalho do sistema em `/usr/share/applications/assella.desktop`. Se já instalou pelo pacote Arch, não use também o instalador AppImage.
:::

### Notas do instalador (AppImage)
- O instalador baixa e instala o ASSella em `~/.local/share/ACCELA`.
- Se detectar uma instalação existente do ACCELA, o script faz backup do binário anterior e cria um link simbólico de compatibilidade.
- O instalador **não** apaga os jogos instalados.
- O script não migra explicitamente as configurações do aplicativo, então mantenha um backup de qualquer configuração importante antes de continuar.

---

## 6. Lista de verificação final

::: danger Important for SteamOS / Game Mode (and Big Picture) Users
Before booting back into **Game Mode** (or Big Picture), **verify in Desktop Mode** that **SLSsteam + ASSella + AT0-M plugins** are all working properly first (check **Settings → Health** in ASSella and confirm Steam launches cleanly in Desktop Mode). Returning to Game Mode before verifying this in Desktop Mode carries a high chance of triggering a **Game Mode boot loop**.

If you do get stuck in a boot loop, use a USB keyboard and follow the **[TTY Recovery Guide](/recovery-tty)** to boot back into Desktop Mode.
:::

- [x] Obtained your Hubcap Manifest API key.
- [x] Installed or updated Headcrab if required.
- [x] Installed ASSella.
- [x] Configured your Hubcap Manifest API key in ASSella.
- [x] Verified SLSsteam, ASSella, and plugins work in **Desktop Mode** before switching to Game Mode.
- [x] Confirmed that the application launches correctly.

---

### Precisa de ajuda?

Para dúvidas sobre configuração, entre no [Hubcap Discord Server](https://discord.gg/hubcapsmanifest) e acesse `#help` &rarr; `#support-steamdeck-and linux`.

*Créditos do guia: @darealdari*
