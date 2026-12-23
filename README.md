<p align="center">
  <img src="docs/public/logo.png" width="128" height="128" alt="Logo do ASSella" />
</p>

<h1 align="center">ASSella-BR</h1>

<p align="center">
  <strong>Fork do ASSella traduzido para português brasileiro (pt-BR)</strong>
</p>

<p align="center">
  Gerenciador de download de depots do Steam com extras, companheiro do SLSsteam,
  feito em Qt para Linux e ARM64 — agora com interface, CLI, Web UI e logs em português.
</p>

<p align="center">
  <a href="https://github.com/LucianoSKz/ASSella-BR/releases"><img src="https://img.shields.io/github/v/tag/LucianoSKz/ASSella-BR?label=beta&color=orange" alt="Release beta"></a>
  <a href="https://github.com/LucianoSKz/ASSella-BR/releases/latest"><img src="https://img.shields.io/github/v/release/LucianoSKz/ASSella-BR?label=stable&color=brightgreen" alt="Release estável"></a>
  <a href="https://github.com/LucianoSKz/ASSella-BR/releases"><img src="https://img.shields.io/badge/arch-x86__64%20%7C%20arm64-blue" alt="x86_64 | ARM64"></a>
  <a href="https://github.com/LucianoSKz/ASSella-BR/stargazers"><img src="https://img.shields.io/github/stars/LucianoSKz/ASSella-BR?color=f4c8ab" alt="Estrelas no GitHub"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue.svg" alt="Licença"></a>
</p>

<p align="center">
  <a href="https://github.com/LucianoSKz/ASSella-BR/releases">Releases</a> &middot;
  <a href="https://lucianoskz.github.io/ASSella-BR/">Documentação</a> &middot;
  <a href="https://lucianoskz.github.io/ASSella-BR/install">Guia de instalação (ASSella-BR)</a> &middot;
  <a href="https://github.com/niwia/ASSella">ASSella original</a>
</p>

---

### Instalação

**AppImage (qualquer distro)** — baixa e instala o ASSella-BR:

```bash
curl -fsSL https://raw.githubusercontent.com/LucianoSKz/ASSella-BR/main/install.sh | bash
```

**Arch Linux (pacman)** — assistente igual ao do AppImage, com passo do Headcrab (SLSsteam) e escolha entre Estável e Beta; adiciona o repositório `[assella]` ao `/etc/pacman.conf` e instala o pacote:

```bash
curl -fsSL https://raw.githubusercontent.com/LucianoSKz/ASSella-BR/main/install_arch.sh | bash
```

Para pular o assistente use `| bash -s -- --yes`, ou fixe o canal com `--stable` / `--beta`.

Também dá para baixar o AppImage ou o `.pkg.tar.zst` direto na [página de releases](https://github.com/LucianoSKz/ASSella-BR/releases). Para adicionar o repositório pacman manualmente, inclua no `/etc/pacman.conf` (troque `arch-repo` por `arch-repo-beta` para o canal beta):

```ini
[assella]
SigLevel = Optional TrustAll
Server = https://github.com/LucianoSKz/ASSella-BR/releases/download/arch-repo
```

Depois rode `sudo pacman -Sy assella` (ou `sudo pacman -U assella-<versão>-1-x86_64.pkg.tar.zst` para o pacote avulso).

Passo a passo completo (Steam Deck etc.): [documentação do ASSella-BR](https://lucianoskz.github.io/ASSella-BR/install).

### Capturas de tela (pt-BR)

<p align="center">
  <img src="screenshots/configuracoes-ptbr.png" width="900" alt="Configurações do ASSella em português, com seletor de idioma" />
</p>

<p align="center">
  <img src="screenshots/biblioteca-ptbr.png" width="900" alt="Biblioteca de jogos em português" />
</p>

### Idiomas

A interface é localizável por catálogos JSON em [`src/res/i18n/`](src/res/i18n/): o inglês é o texto-fonte e cada idioma é um arquivo (ex.: `pt_BR.json`), com fallback automático para o inglês. O idioma é detectado das configurações, da variável `ASSELLA_LANG` ou do locale do sistema, e pode ser trocado em **Configurações → ASSella → Idioma** (vale após reiniciar).

O português brasileiro está completo: interface gráfica, CLI/TUI, Web UI, logs e o template do SLSsteam. Para adicionar um idioma, veja [`src/res/i18n/README.md`](src/res/i18n/README.md).

### Sobre este fork

ASSella-BR é um fork de [niwia/ASSella](https://github.com/niwia/ASSella) mantido por [LucianoSKz](https://github.com/LucianoSKz), com tradução pt-BR completa e pequenos ajustes (ex.: botão do GitHub apontando para este repositório). Bugs de tradução: abra uma issue aqui; bugs do ASSella em si: considere reportar também no repo original.

A tradução para português foi produzida com auxílio de inteligência artificial, pela Muse Ember 1.1, com verificação automatizada de placeholders/cobertura e revisão visual das telas. Encontrou um erro de tradução? Abra uma issue.

Licença: GPL-3.0 (ver [`LICENSE`](LICENSE)).