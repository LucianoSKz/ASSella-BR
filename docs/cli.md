# Interface de linha de comando (CLI)

O ASSella inclui uma CLI moderna, sem interface gráfica, feita com [Python Rich](https://github.com/Textualize/rich). Ela permite verificar atualizações, consultar bibliotecas locais do Steam, pesquisar repositórios de manifestos online e baixar jogos direto do terminal ou de uma sessão SSH headless, sem precisar de ambiente desktop nem de servidor gráfico X11/Wayland.

::: tip Disponibilidade
A interface Rich moderna está atualmente disponível no canal de lançamento **Canary** (branch `canary`) e pode ser executada pelo AppImage canary ou direto do código-fonte.
:::

---

## Como executar

Você invoca os comandos da CLI com o argumento `-cli` (ou `--cli`):

```bash
# Se estiver usando o AppImage baixado:
./ASSella.AppImage -cli <comando> [argumentos] [opções]

# Se estiver rodando do repositório de código:
python3 src/main.py -cli <comando> [argumentos] [opções]

# Ou usando o script launcher:
./run.sh -cli <comando> [argumentos] [opções]
```

Para exibir a referência de comandos embutida a qualquer momento:
```bash
./ASSella.AppImage -cli --help
```

---

## Comandos e fluxos

### 1. Verificação de atualizações de todos os jogos (`update-all`)

Verifica todos os jogos instalados e gerenciados pelo ASSella em todas as bibliotecas do Steam detectadas, comparando com os repositórios remotos de manifestos:

```bash
./ASSella.AppImage -cli update-all
```

**O que faz:**
- Escaneia todas as pastas locais de biblioteca do Steam.
- Filtra os jogos gerenciados pelo ASSella (`ACCELA`, `AT0-M`, `DLC-Only`).
- Consulta as APIs de manifestos do Hubcap / Steam em modo headless.
- Mostra uma tabela interativa de resultados com indicadores de status (`✓ Atualizado`, `▲ Atualização disponível`, `AT0-M`, `? Desconhecido`).
- Guarda o resultado em cache no `UpdateStatusCache` e imprime um resumo detalhado.

---

### 2. Busca e listagem da biblioteca local (`library search` / `list`)

Pesquisa nas bibliotecas de jogos instalados ou lista todos os jogos gerenciados no momento:

```bash
# Busca jogos instalados por título ou AppID:
./ASSella.AppImage -cli library search "Slay"

# Lista todos os jogos instalados nas bibliotecas do Steam:
./ASSella.AppImage -cli list
```

**Colunas da tabela:**
- **AppID**: ID de aplicativo do Steam.
- **Nome do jogo**: título resolvido a partir dos manifestos e dos metadados locais.
- **Build ID**: versão da build instalada atualmente.
- **Modo**: selo do modo de gerenciamento (`ACCELA`, `AT0-M`, `DLC-Only` ou `Steam`).
- **Caminho da biblioteca**: diretório da biblioteca do Steam onde os arquivos do jogo estão guardados.

---

### 3. Busca online de manifestos no Hubcap (`search`)

Pesquisa no repositório online de manifestos do Hubcap por jogos e mostra o histórico de uploads:

```bash
./ASSella.AppImage -cli search "Cyberpunk"
```

**Saída:**
- Resultados ranqueados com datas de upload e sinalização de disponibilidade do manifesto (`Available` / `Missing`).
- O comando exato para baixar qualquer AppID encontrado.

---

### 4. Download e instalação de jogos (`download`)

Baixa e configura jogos usando o DepotDownloader direto do terminal:

```bash
# Baixar por AppID:
./ASSella.AppImage -cli download 1091500

# Baixar pelo título do jogo (mostra resultados ranqueados se houver vários):
./ASSella.AppImage -cli download "Hollow Knight"
```

#### Opções e flags de download

| Flag | Descrição |
|---|---|
| `--auto`, `--smart` | Seleciona automaticamente os depots recomendados para o sistema operacional atual (pula as perguntas interativas). |
| `--all` | Seleciona todos os depots disponíveis (incluindo trilhas sonoras, pacotes de idioma e conteúdo opcional). |
| `--branch <name>` | Especifica o branch do Steam de destino a baixar (ex.: `public`, `beta`, `experimental`). |
| `--dest <path>` | Instala em um diretório de destino específico, em vez de consultar as bibliotecas do Steam. |
| `--help` | Mostra as opções e exemplos do comando de download. |

#### Exemplos

```bash
# Download inteligente com os depots recomendados para Linux / Proton:
./ASSella.AppImage -cli download 1091500 --smart

# Baixar um branch beta específico:
./ASSella.AppImage -cli download "Hollow Knight" --branch beta --smart

# Baixar para um diretório personalizado:
./ASSella.AppImage -cli download 2868840 --dest /mnt/fast_nvme/games --smart

# Baixar todos os depots:
./ASSella.AppImage -cli download 1091500 --all
```

---

## Controles do menu interativo

Quando executado de forma interativa, sem flags automáticas:

### 1. Seleção de branch
Se o jogo tiver vários branches no Steam PICS:
- Uma tabela mostra o nome de cada branch, o build ID e a descrição.
- Digite o número (ex.: `2`), o nome do branch (ex.: `beta`), ou pressione <kbd>Enter</kbd> para aceitar o branch padrão/atual.

### 2. Seleção de depots
Uma tabela colorida mostra todos os depots disponíveis, com marcações de sistema operacional, idioma, tamanho e um indicador **`Auto`**:
- **`✓`**: depot recomendado para a sua plataforma (Proton / Linux nativo).
- **`-`**: depot opcional (trilhas sonoras bônus, artbooks, binários de outro sistema operacional etc.).

**Sintaxe da resposta:**
- <kbd>Enter</kbd>: aceita todos os depots recomendados automaticamente.
- `1,2,4`: seleciona números específicos de depots.
- `1-3`: seleciona um intervalo numérico.
- `all` ou `*`: seleciona todos os depots.
- `none` ou `0`: desmarca todos os depots.
- `smart` ou `auto`: seleciona os depots recomendados.
- `q`: cancela a operação.

### 3. Seleção de destino
- Mostra uma tabela com as pastas de biblioteca do Steam detectadas.
- Pressione <kbd>Enter</kbd> para selecionar a biblioteca `[1]` ou escolha outro número.

### 4. Download ao vivo e pós-processamento
- Exibe uma barra de progresso do Rich com porcentagem, velocidade de download (`MB/s`) e status dos arquivos.
- Ao terminar, dispara automaticamente o pós-processamento:
  - Integração do manifesto e preenchimento do depotcache.
  - Registro do manifesto ACF (pela descoberta nativa do SLSsteam).
  - Permissões de execução (`chmod +x` no Linux).
  - Componentes opcionais (aplicação automática do emulador Goldberg ou remoção de DRM com Steamless, se ativados nas configurações).

---

## Saída de diagnóstico e detalhada

Por padrão, o modo CLI silencia os logs de fundo do framework e imprime apenas as tabelas Rich formatadas e mensagens de status. Os logs completos continuam sendo gravados em:
`~/.local/share/ACCELA/logs/assella_<timestamp>.log`

Para imprimir os logs completos de depuração direto no console durante a execução, use `--verbose` ou `-v`:

```bash
./ASSella.AppImage -cli --verbose search "Elden"
```
