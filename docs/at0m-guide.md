# AT0-M (downloads nativos do Steam)

O **AT0-M** deixa o cliente do Steam baixar seus jogos. O ASSella não baixa nada sozinho aqui. Em vez disso, ele diz ao Steam (através do **SLSsteam**) quais jogos, depots e chaves usar, e alguns pequenos **plugins** dentro do Steam fazem o resto.

Para o Steam, um jogo do AT0-M parece um jogo que você possui: aparece na sua biblioteca, baixa dos servidores do Steam e se atualiza sozinho.

::: tip Primeira vez aqui?
Comece por [Baixar jogos](/downloading). Esta página explica as configurações por trás do **jeito AT0-M** e o que acontece por baixo dos panos.
:::

## O que você precisa

1. **SLSsteam (Headcrab)** instalado e o Steam iniciado através dele. Veja o [Guia de instalação](/install).
2. Uma **chave de API do Hubcap** salva em **Configurações → Provedores**.
3. Os **plugins** ativados e instalados (abaixo).

Se faltar algo, **Configurações → Saúde** mostra em vermelho, e o diálogo de método de download deixa **Steam** acinzentado.

---

## A aba de configurações do AT0-M

Abra **Configurações → at0-m**. Ela tem duas sub-abas.

### Geral

![Aba Geral do AT0-M](/images/guide/atom-general.png)

| Opção | O que faz |
| :--- | :--- |
| **Ativar plugins** | A chave mestra. Instala os plugins e define `Plugins: yes` no `config.yaml` do SLSsteam. Ative isto primeiro. |
| **Iniciar download com o Steam** | O que o Steam faz depois que um jogo é registrado. **Início automático**: começa a baixar na hora. **Adicionar apenas**: só adiciona à sua biblioteca, e você clica em *Instalar* quando quiser. **Perguntar sempre**: pergunta a cada vez. |
| **Comportamento de download somente DLC** | Para jogos em que você tem o jogo base e só adiciona DLCs: baixar a DLC pelo Steam (**Iniciar nativo**), pelo ASSella (**Iniciar ASSella**) ou **Perguntar sempre**. Veja o [guia do Modo somente DLC](/guides/dlc-only). |
| **Gerenciar plugins** | Um botão por plugin. **Verde** = instalado e atualizado. Clique para verificar atualizações ou para desligar um plugin opcional. **Cinza** = não instalado (clique para instalar) ou ainda indisponível. Veja [Plugins](/plugins). |
| **Extras** | Plugins opcionais, como o Lettuce. |
| **Estou usando plugins personalizados (Avançado)** | Só para quem roda os próprios plugins. O ASSella para de verificar os plugins dele. Você assume o risco. |

Se o ASSella encontrar na sua pasta do SLSsteam plugins que ele não publica, aparece um botão **Revisar**. Plugins desconhecidos podem conflitar com o SpaceBunny e o Styx.

### Avançado

![Aba Avançado do AT0-M](/images/guide/atom-advanced.png)

- **Provedor MRC do SpaceBunny:** onde o SpaceBunny pede o *manifest request code* (veja abaixo). A **Autoridade principal** é consultada primeiro; o **Resgate secundário**, se a primeira falhar. *Nenhum* desliga o resgate.
- **Styx:** ativa a emenda de tickets de propriedade, define o modo (**Inserir** é o recomendado) e o **AppID de reserva** (480).
- **Lobster:** ativa a recuperação de configuração e se deve mostrar uma notificação na área de trabalho quando ele repara algo.

![Aba Avançado do AT0-M, continuação](/images/guide/atom-advanced-2.png)

- **Cloudflare Worker:** a rota alternativa usada quando sua operadora bloqueia um site. O **Modo proxy** escolhe **Reserva** (tenta direto primeiro; recomendado), **Sempre** (sempre usa o worker) ou **Nunca** (só direto).
- **Salvar alterações** grava tudo em `~/.config/SLSsteam/katamari.conf.lua`. **Restaurar padrões** volta aos padrões.

---

## Como funciona um download do AT0-M

O que acontece quando você clica em **Registrar no AT0-M**:

1. **O ASSella grava o jogo no `config.yaml` do SLSsteam:**
   - o jogo e as DLCs dele (`AdditionalApps`),
   - os depots que o Steam pode baixar (`AdditionalDepots`),
   - as chaves que os desbloqueiam (`DecryptionKeys`).

   O SLSsteam pega a mudança na hora, sem reiniciar o Steam.
2. **O Steam inicia o download** (ou espera por você, se escolheu *Adicionar apenas*). Antes de baixar qualquer depot, o Steam precisa de duas coisas:
   - **a chave de descriptografia:** o SpaceBunny entrega ao Steam a chave da sua configuração.
   - **um manifest request code (MRC):** um código de curta duração que permite ao Steam buscar a lista de arquivos do depot. O SpaceBunny busca esse código para o Steam.
3. **O Steam baixa, instala e depois atualiza o jogo** sozinho, como faz com um jogo que você possui.

### Alternativas: o que acontece quando algo falha

O SpaceBunny tenta suas opções em uma ordem fixa, para que um site fora do ar não pare seu download:

1. **Direto:** pergunta à **Autoridade principal** e depois ao provedor de **Resgate secundário** por uma conexão normal.
2. **Lettuce, uma vez:** se todos falharam (por exemplo, sua operadora bloqueia), o Lettuce tenta cada provedor **uma vez** pelo seu proxy, ou pelo Cloudflare worker se você não tiver proxy.
3. **Recuo:** se tudo falhou, o SpaceBunny espera um pouco antes de tentar aquele depot de novo, em vez de martelar os servidores.

As respostas são conferidas antes de usar: qualquer coisa que não seja um código válido (8–20 dígitos) é descartada, em vez de entregue ao Steam.

O **Lobster** vigia seu `config.yaml` em segundo plano. Se uma atualização do SLSsteam tirar os depots ou as chaves dele, o Lobster coloca de volta.

---

## Plugins e atualizações

- **Instalar ou atualizar:** **Configurações → at0-m → Gerenciar plugins** e clique em um plugin. O ASSella baixa o plugin da sua lista assinada, confere a assinatura e copia para `~/.config/SLSsteam/plugins/`.
- **Plugins obrigatórios** (SpaceBunny, Styx, Lobster) não podem ser desligados enquanto o AT0-M estiver ativo.
- **Plugins opcionais** (Lettuce) podem ser desligados. Clicar em um plugin opcional verde pergunta se você quer desligá-lo ou procurar uma atualização.
- **Depois de atualizar**, reinicie o Steam para ele carregar a nova versão do plugin.

O que cada plugin faz: [Plugins](/plugins).

## Mover jogos entre os modos

Na [aba Info](/game-details#info) de um jogo, **Mover para o AT0-M** entrega um jogo baixado pelo ASSella ao Steam, e **Mover para o ASSella** faz o contrário. Se o jogo tiver build fixada, [modo somente DLC](/guides/dlc-only), proxy EOS ou Goldberg aplicado, o ASSella mostra o que fará com cada um antes de mover.

## O Uran e o Epsilon usam a mesma configuração

O [Uran](/uran) (Modo Jogo) e o [Epsilon](/epsilon) (seu navegador) registram jogos exatamente como o ASSella. Eles gravam no mesmo `config.yaml`, dependem dos mesmos [plugins](/plugins) e compartilham a mesma chave do Hubcap.
