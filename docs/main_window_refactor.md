# Plano de refatoração da MainWindow e atualizações de dependências

## Estado atual

- **Arquivo:** `src/ui/main_window.py`
- **Tamanho:** 2867 linhas, 105 métodos, 173 atributos de instância
- **Acoplamento:** 473 referências de outros módulos (`self.main_window.*`)
- **Principais dependentes:** `ui_state_manager.py` (20+ acessos diretos a atributos), `simplified_terminal.py`, `game_details/workshop_tab.py`, `resize_handle.py`
- **Managers que ela possui:** TaskManager, UIStateManager, JobQueueManager, GameManager, AppUpdateManager, WebServerManager

## Atualizações recentes de dependências (Q4 2026)

Essas atualizações já foram aplicadas e devem ser levadas em conta em qualquer trabalho de refatoração:

### 1. Qt 6.11.0 / PyQt6 6.11.0
- **Impacto:** suporte nativo aos protocolos Wayland `fractional-scale-v1` e `cursor-shape-v1`
- **Benefício:** renderização nítida em escala de 125%, 150% e 175% no Steam Deck acoplado
- **Mudança necessária:** adicionar a política DPI PassThrough em `src/main.py` antes de inicializar o `QApplication()`:

```python
from PyQt6.QtCore import Qt
# BEFORE app = QApplication(sys.argv):
app.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
```

- **Nota:** isso ainda NÃO foi aplicado — deve ser feito na Fase 0 da refatoração.

### 2. Migração da CLI Python para o Rich
- **Impacto:** substituiu o `urwid` pelo `rich` nos fluxos de terminal
- **Novos arquivos:** `src/ui/text_menus.py` (1010 linhas de menus com Rich)
- **Arquivos atualizados:** `src/managers/cli_manager.py` (840 linhas atualizadas)
- **Benefício:** CLI interativa para seleção de depots, escolha de DLCs e acesso via SSH sem redirecionamento X11

### 3. Build standalone com Python 3.13.18
- **Impacto:** CPython enxuto reduz o tamanho do AppImage
- **Benefício:** downloads menores e pegada em disco um pouco menor

## Problema

A MainWindow é um "objeto-deus" (god object). Ela cuida da construção da UI, orquestração de managers, sequência de boot, estatísticas do painel, rastreamento de progresso, estado do tema, arrastar e soltar, ponte com o servidor web, alças de redimensionamento, rotação de frases e verificação de atualizações — tudo em um arquivo só. Isso torna difícil testar, difícil de navegar e cria um acoplamento profundo, em que managers acessam direto a árvore de widgets da MainWindow.

## Divisão proposta em módulos

| Módulo alvo | Linhas (est.) | Responsabilidade | Extraído de |
|---|---|---|---|
| `main_window.py` | ~700 | Casca da janela, orquestração de managers, roteamento de eventos, arrastar/soltar, redimensionamento | Permanece |
| `ui/dashboard.py` | ~400 | Exibição de estatísticas, status do SLS, sincronização Denuvo, estatísticas do Hubcap, frases | `_create_drop_zone` L1173, `refresh_system_status` L1559, `_collect_system_status` L1598, `refresh_hubcap_stats` L1918, `rotate_quote` L1802 |
| `ui/progress.py` | ~350 | Barra de progresso do download, rótulo de velocidade, controles de mídia, atualização de estilo | `_create_progress_section` L1373, `_update_progress_bar_style` L1479, `update_progress_bar_style` L1447 |
| `ui/boot.py` | ~300 | Verificações de inicialização, aquecimento do steamdb, arquivamento de plugins, cache Denuvo, limpeza de imagens | `__init__` L299-345 (`run_boot_checks`), `_schedule_steamdb_warmup` L895 |
| `ui/theme_proxy.py` | ~100 | Cor de destaque/fundo, fonte, resolução de cores semânticas | Espalhado pelo `__init__`, acessos do `ui_state_manager.py` |

## Fases da refatoração

### Fase 0: correção DPI PassThrough (1 linha, fazer primeiro)
**Arquivo:** `src/main.py`
**Mudança:** adicionar antes de `app = QApplication(sys.argv)`:
```python
app.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
```
**Por quê:** o Qt 6.11 suporta escala fracionária nativamente, mas o arredondamento padrão deixa a UI borrada no Wayland com escala de 125%/150%/175%. É uma correção de uma linha que tem prioridade sobre todo o resto.

### Fase 1: extrair a seção de progresso (baixo risco, ganho rápido)
- Criar `ui/progress.py` com a classe `ProgressSection(QWidget)`
- Mover `_create_progress_section()` (L1373), `_update_progress_bar_style()` (L1479), `update_progress_bar_style()` (L1447), `update_media_buttons_style()` (L1451)
- Atributos a mover: `progress_container`, `progress_layout`, `progress_bar`, `speed_label`, `progress_controls_widget`, `media_pause_button`, `media_cancel_button`, `_web_status_snapshot`
- Expor sinais: `pause_clicked`, `cancel_clicked`
- A MainWindow guarda `self.progress_section = ProgressSection()` e conecta os sinais

### Fase 2: extrair o painel (risco médio)
- Criar `ui/dashboard.py` com a classe `DashboardWidget(QWidget)`
- Mover a parte do painel de `_create_drop_zone()` (L1203-1370), `refresh_system_status()` (L1559), `_collect_system_status()` (L1598), `refresh_hubcap_stats()` (L1918), `rotate_quote()` (L1802), `_refresh_quote_display()` (L1814)
- Atributos a mover: `dashboard_widget`, `usage_value`, `expiry_value`, `update_all_btn`, `steam_updates_value`, `sls_lbl`, `sls_status_value`, `slssteam_lbl`, `slssteam_status_value`, `denuvo_sync_lbl`, `denuvo_sync_value`, `hubcap_api_value`, `quote_label`, `quote_timer`, lista `quotes`
- O StatusPager continua separado (já é um widget próprio em `ui/status_pager.py`)
- O painel emite os sinais: `update_all_clicked`, `status_refresh_needed`

### Fase 3: proxy de tema (reduz o acoplamento)
- Criar `ui/theme_proxy.py` com a classe `ThemeProxy(QObject)`
- Propriedades: `accent_color`, `background_color`, `font`
- Emite o sinal `theme_changed(accent, background, font)`
- Substituir todos os `self.main_window.accent_color` → `self.main_window.theme.accent_color`
- Atualizar o `ui_state_manager.py` para ler/gravar pelo proxy em vez de acessar o atributo direto
- Só isso elimina ~20 acessos de atributos entre módulos

### Fase 4: gerenciador de boot (risco maior, precisa de testes)
- Criar `ui/boot.py` com a classe `BootSequence` (não é widget — é um orquestrador puro)
- Mover a função interna `run_boot_checks()` (L299-345), `_schedule_steamdb_warmup()` (L895), `_show_canary_welcome()` (L355), `_prompt_experimental_features_once_if_needed()` (L364)
- A BootSequence recebe `main_window` e `settings` como argumentos do construtor
- Roda em uma thread de fundo e emite sinais para atualizações de UI na thread principal
- A MainWindow chama `self.boot = BootSequence(self, self.settings); self.boot.run()`

### Fase 5: limpeza
- Remover imports redundantes de tipo `from ui.main_window import MainWindow` onde possível
- Atualizar o `ui_state_manager.py` para usar o proxy de tema
- Verificar que não há regressões no tempo de boot nem na responsividade da UI

## Restrições rígidas

1. **Nenhuma mudança de comportamento** — é refatoração puramente estrutural
2. **Todos os sinais/slots Qt devem continuar funcionando** — widgets extraídos emitem sinais e a MainWindow os conecta
3. **Referências `self.main_window` nos managers** — reduzir via proxy de tema, mas não eliminar de todo (managers legitimamente precisam do contexto da janela para abrir diálogos)
4. **Arrastar e soltar continua na MainWindow** — `dragEnterEvent`/`dropEvent` estão fortemente acoplados à geometria da janela
5. **A inicialização dos managers continua na MainWindow** — `_initialize_managers()` (linha 553) é a raiz de composição
6. **A CLI Rich deve continuar funcionando** — não quebrar `ui/text_menus.py` nem `cli_manager.py` durante a refatoração

## Métricas de sucesso

- `main_window.py` com menos de 800 linhas
- Zero acessos do tipo `self.main_window.accent_color` fora da MainWindow
- Cada módulo extraído importável de forma independente, sem acionar toda a pilha de UI
- Nenhuma regressão no tempo de boot nem na responsividade da UI
- Política DPI PassThrough aplicada (escala fracionária funcionando no Wayland)

## Dependências a considerar

- `ui/widgets/simplified_terminal.py` - import de tipo da MainWindow
- `ui/widgets/resize_handle.py` - import de tipo da MainWindow
- `ui/dialogs/game_details/workshop_tab.py` - import de tipo da MainWindow
- `managers/ui_state_manager.py` - 20+ acessos diretos a atributos
- `managers/cli_manager.py` - usa a CLI Rich, garantir compatibilidade
- `ui/text_menus.py` - menus com Rich, não devem ser afetados pela refatoração da MainWindow
