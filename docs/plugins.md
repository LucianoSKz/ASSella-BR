# Plugins

Os plugins são pequenos scripts Lua que rodam dentro do Steam através do SLSsteam. São eles que fazem os downloads do [AT0-M](/at0m-guide) funcionarem. Você instala e atualiza em **Configurações → at0-m → Gerenciar plugins**.

| Plugin | Em uma linha | Necessário? |
| :--- | :--- | :--- |
| **SpaceBunny** | Entrega ao Steam os depots, as chaves de descriptografia e os códigos de solicitação de manifesto necessários para baixar seus jogos. | Obrigatório |
| **Styx** | Dá aos jogos os "tickets" de propriedade do Steam, para que jogos protegidos por SteamStub iniciem. | Obrigatório |
| **Lobster** | Recoloca seus depots e chaves em `config.yaml` se uma atualização do SLSsteam os remover. | Obrigatório |
| **Lettuce** | Tenta novamente, uma vez, requisições bloqueadas pelo seu proxy ou por um Cloudflare worker, para quando sua operadora bloqueia um site. | Opcional (ativo por padrão) |
| **Pineapple** | Coloca os manifestos do Hubcap no cache do Steam antecipadamente, para que as atualizações continuem funcionando quando todos os provedores de códigos estiverem fora do ar. | Em breve |

## Como eles trabalham juntos

```
Steam quer um depot
      │
      ▼
 SpaceBunny ── pergunta aos provedores de código diretamente (principal, depois resgate)
      │           │
      │           └─ todos falharam? ──► Lettuce tenta cada um de novo, uma vez, por um proxy/worker
      │
      ├─ entrega ao Steam a chave + o código ──► Steam baixa
      │
 Styx ── faz a verificação de propriedade do jogo passar quando ele inicia
 Lobster ── mantém o config.yaml completo em segundo plano
```

## Onde eles ficam

- Os plugins: `~/.config/SLSsteam/plugins/`
- As configurações deles: `~/.config/SLSsteam/katamari.conf.lua`, gravado pelo ASSella (**Configurações → at0-m → Avançado**). A chave do Hubcap também fica compartilhada ali com o Uran e o Epsilon.

::: tip Uran e Epsilon
O [Uran](/uran) e o [Epsilon](/epsilon) não trazem plugins próprios. Eles usam os plugins que o ASSella instalou. Se um jogo do AT0-M adicionado pelo Uran ou pelo Epsilon não baixar, confira primeiro em **Configurações → at0-m → Gerenciar plugins** no ASSella.
:::

## Plugins personalizados

Use **Estou usando plugins personalizados (Avançado)** somente se você roda seu próprio conjunto de plugins. O ASSella então para de verificar ou atualizar os plugins dele. Plugins que o ASSella não conhece aparecem em **Revisar**, porque podem conflitar com o SpaceBunny e o Styx.
