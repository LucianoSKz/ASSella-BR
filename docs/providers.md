# Provedores de manifestos e chaves

O ASSella busca manifestos do Steam e chaves de depots através de um backend plugável. Cada
provedor declara o que sabe fazer com flags de `Capability`, e a fachada direciona
cada operação para um provedor que possa atendê-la.

Os downloads de pacote (bundle) usam o provedor selecionado nas Configurações, e essa escolha é
**estrita**: um erro dele é reportado ao usuário em vez de ser respondido em silêncio por outro
backend. A cadeia automática de alternativas continua atendendo as agregações somente leitura
(contents, health, account stats, search, depot-key
index) e o valor manual `auto`, que nenhuma interface grava.

`core.morrenus_api` agora é um **shim de compatibilidade** que reexporta
`core.manifest_provider`; todos os pontos de chamada existentes continuam funcionando sem mudança. Código novo
deve importar `core.manifest_provider`.

## Camadas

- `core/providers/base.py` — `Capability`, `ManifestProvider`, erros tipados,
  `normalize_bundle()` (achata ZIPs aninhados no layout canônico).
- `core/providers/registry.py` — registro de provedores e consulta de capacidades.
- `core/providers/hubcap_impl.py` — cliente HTTP do Hubcap (o antigo
  interior do `core.morrenus_api`).
- `core/providers/hubcap.py` — adaptador do provedor Hubcap.
- `core/providers/vapor.py` — motor local at0-m (um manifesto grátis por GID).
- `core/providers/ryuu.py` — Ryuu's Manifests.
- `core/providers/luatools.py` — LuaTools (Luie) + fallback opcional do Sushi.
- `core/manifest_provider.py` — fachada: seleção, caminhos canônicos de cache,
  seleção de branch, agregação de capacidades.
- `utils/isp_bypass.py` — transporte do Hubcap: `execute_provider_request(...)`
  (domínio/limite de taxa parametrizados); `execute_hubcap_request` é o
  embrulho que preserva o comportamento do Hubcap.
- `utils/kuroko/` — o transporte Stealth: `stealth_http_request(...)` roteia o tráfego
  do Ryuu/LuaTools por WARP/WireGuard/proxies personalizados e aplica o
  `rate_limit` declarado pelo provedor.

## Matriz de capacidades (verificada)

| Capacidade | vapor | hubcap | ryuu | luatools |
|---|---|---|---|---|
| `SINGLE_MANIFEST` | ✅ | ✅ | ❌ | ❌ |
| `BUNDLE_DOWNLOAD` | ❌ | ✅ | ✅ | ✅ |
| `NATIVE_BRANCH` | n/a | ❌ | ✅ | ❌ |
| `CONTENTS` | ❌ | ✅ | ❌ (derivado do ZIP) | ❌ (derivado do ZIP) |
| `DEPOT_KEY_INDEX` | ❌ | ✅ | ❌ | ❌ |
| `SEARCH` | ❌ | ✅ | ❌ (`ryuu_games.json` local opcional) | ❌ |
| `ACCOUNT_STATS` | ❌ | ✅ | ❌ | ❌ |
| `HEALTH` | ❌ | ✅ | ✅ | ✅ |
| `REQUEST_MISSING` | ❌ | ❌ | ✅ | ❌ |

## Seleção e estritividade

- Configuração `manifest_bundle_provider` (Configurações → Provedores):
  `hubcap` (padrão), `ryuu` ou `luatools`.
- A seleção é estrita: o provedor escolhido atende todos os pacotes, e os erros dele
  aparecem para o usuário em vez de serem tentados de novo em outro provedor. Nenhuma interface grava `auto`.
- A cadeia de alternativas vale para as agregações somente leitura acima e para um
  `auto` definido à mão.
- Manifestos avulsos sempre tentam primeiro o motor local Vapor e depois o Hubcap.
- Pacotes de provedores sem endpoint `/contents` derivam o conteúdo do ZIP em cache;
  sem provedor de busca, a pesquisa recorre ao Steam Community SearchApps.

## Notas do Ryuu (verificadas em 2026-11-27)

- URL base `https://generator.ryuu.lol`; autenticação via `X-Auth-Key`
  (`ryuu_auth_key`, código permanente obtido em `/login`).
- `GET /api/download/{appid}` retorna um ZIP com `{appid}.lua` e membros planos
  `{depot}_{gid}.manifest` — já no formato canônico, sem adaptador.
  `file_type=manifest` é idêntico; `file_type=lua` retorna o lua como texto.
- Pacotes de branch são nativos: `?branch=<name>` retorna um ZIP canônico do branch.
  **Nunca envie `branch=public`** — isso dá 404 ("Game not found").
- Os downloads funcionam de forma anônima; uma chave inválida/expirada não pode bloqueá-los, então
  o cliente tenta mais uma vez sem o cabeçalho em 401/403. `/request*` exigem a chave.
- `/api/manifest-keys` dá 403 mesmo com chave válida → não há índice de chaves de depots.
- O limite de taxa é rígido (~5 requisições de rajada → HTTP 429). As requisições passam pelo transporte Stealth,
  que aplica o teto declarado de `(1, 5s)` por host; o provedor
  adiciona um intervalo de espera de 60s após um 429.
- Sem busca, cota/estatísticas ou endpoint de geração por depot.

## Adicionando um provedor

1. Crie uma subclasse de `ManifestProvider` em `core/providers/<name>.py`.
2. Declare `meta = ProviderMeta(id=..., label=..., capabilities=frozenset({...}))`.
3. Implemente só os métodos das capacidades declaradas. Os padrões levantam
   `CapabilityNotSupported`, que a fachada trata como "tente o próximo provedor".
4. Declare `rate_limit = (requests, per_seconds)` se o endpoint tiver limite de
   taxa, e envie as requisições por
   `utils.kuroko.stealth_http_request(..., rate_limit=...)` para que o proxy Stealth
   e o ritmo sejam aplicados. (`utils.isp_bypass.execute_provider_request` é o
   transporte alternativo, o que o Hubcap usa.)
5. Registre em `core/providers/__init__.py::register_builtins`.
6. Adicione as credenciais em uma nova configuração e estenda a ocultação de dados em `utils/logger.py`.
7. Adicione um script em `scripts/test_*.py` que o exercite com fakes — sem
   rede na CI.
