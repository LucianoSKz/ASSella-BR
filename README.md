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

> For step-by-step installation instructions, Steam Deck setup guides, and troubleshooting, visit the official documentation at **[assella.pages.dev](https://assella.pages.dev/)**.

### Navigation background

The top navigation bar is backed by `src/res/night-sky.jpg`: a centre crop (`6000x600` → `2000x200`) with a subtle midnight-blue tint, from the ESO Milky Way panorama eso0932a by S. Brunier — [ESO/S. Brunier](https://www.eso.org/public/images/eso0932a/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) (crop/colour edits by ASSella).

To use your own starry sky instead, place a JPEG or PNG image at `~/.local/share/ACCELA/data/navigation-background.jpg` (with `$XDG_DATA_HOME` set: `$XDG_DATA_HOME/ACCELA/data/navigation-background.jpg`, the target `get_data_file_path('navigation-background.jpg')` resolves to — a file already at `~/.local/share/ACCELA/navigation-background.jpg` is picked up first; the file name stays `.jpg` but its contents may be PNG or JPEG) and restart ASSella. Missing or unreadable files fall back to the bundled sky.
