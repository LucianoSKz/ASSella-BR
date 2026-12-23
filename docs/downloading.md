# Baixar jogos

O ASSella pode colocar um jogo no seu sistema de duas formas. As duas começam igual: encontre o jogo, escolha o que baixar, confirme.

| | **Jeito ASSella** | **Jeito AT0-M** (Steam nativo) |
| :--- | :--- | :--- |
| Quem baixa | O downloader interno do ASSella | O próprio cliente do Steam |
| Onde aparece o progresso | A barra de progresso do ASSella | A página de Downloads do Steam |
| Atualizações | O ASSella verifica e atualiza (Atualizar tudo) | O Steam atualiza o jogo como qualquer outro |
| Precisa de | Uma chave de API do Hubcap | Uma chave de API do Hubcap, SLSsteam (Headcrab) e os plugins do AT0-M |
| Melhor para | Fixar builds, rollbacks, controle total | Jogos "configurar e esquecer" que se comportam como jogos normais do Steam |

Você pode mover um jogo entre os dois depois, na página de [Detalhes do jogo](/game-details) (**Mover para o AT0-M** / **Mover para o ASSella**).

::: tip Já tem o jogo base no Steam?
Se você só quer baixar ou desbloquear DLCs de um jogo que já possui, veja nosso [guia do Modo somente DLC](/guides/dlc-only).
:::

::: tip Antes de começar
Termine primeiro o [Guia de instalação](/install): sua chave do Hubcap precisa estar salva em **Configurações → Provedores**. Para o jeito AT0-M, ative também **Configurações → at0-m → Ativar plugins** ([configuração do AT0-M](/at0m-guide)).
:::

---

## 1. Encontre o jogo

Digite o nome de um jogo ou um **App ID** do Steam na caixa **Buscar jogos…** na barra de título do ASSella e escolha o jogo na lista.

Você também pode começar a partir de arquivos que já tem, como um `.lua`, `.manifest` ou `.zip`. Veja [Traga seu próprio .lua](/guides/import-lua).

## 2. Escolha como baixar

Se o AT0-M estiver ativado, o ASSella pergunta como este jogo deve ser baixado:

<img src="/images/guide/download-method.png" alt="Diálogo de método de download" width="420" />

- **Steam** — o jeito AT0-M. Fica acinzentado com *Plugins ausentes* ou *AT0-M não pronto* quando o SLSsteam ou os plugins ainda não estão configurados.
- **ASSella** — o downloader interno.
- **Lembrar minha escolha** pula esta pergunta da próxima vez. Você pode mudar quando quiser em **Configurações → Downloads → Comportamento padrão de download** (*Perguntar sempre*, *Iniciar nativo (at0-m)*, *Iniciar ASSella*).

Sem o AT0-M ativado, o ASSella simplesmente usa o downloader dele e esta etapa é pulada.

## 3. Escolha os depots

![Seleção de depots](/images/guide/depot-selection.png)

Um jogo é dividido em **depots** (os arquivos do jogo por plataforma, idiomas, trilha sonora, extras). O ASSella pré-seleciona o que você precisa:

- **Linux: Jogo ▾** — predefinições para a sua plataforma. Depots nativos de Linux são escolhidos quando o jogo tem; caso contrário, Windows (rodado pelo Proton). Trilhas sonoras, artbooks e servidores dedicados ficam de fora, a menos que você marque.
- **Branch** — `public` é a versão normal; outros branches (betas) aparecem quando o jogo tem.
- **Build** — a build que será baixada.
- **Procurar arquivos…** — olhe dentro de um depot antes de baixar.
- **Armazenamento** (jeito ASSella) — a biblioteca do Steam onde instalar, com o espaço livre dela. Defina uma biblioteca preferida ou *Perguntar qual biblioteca todas as vezes* em **Configurações → Downloads**.

Depois clique em **Baixar** (jeito ASSella) ou em **Registrar no AT0-M** (jeito AT0-M).

## 4a. O jeito ASSella: baixar

O ASSella baixa os depots selecionados, grava o manifesto de app do Steam e mostra o progresso na janela principal. Quando termina, o jogo aparece na sua biblioteca do Steam como instalado — reinicie o Steam se ele estiver aberto.

Atualizações: o ASSella verifica seus jogos e oferece **Atualizar tudo** na tela principal. Um jogo pode ser excluído individualmente (**Atualizar tudo: Excluir** na aba Info) ou congelado com **Fixar build**.

## 4b. O jeito AT0-M: registrar no Steam

O ASSella grava os apps, os depots e as chaves de descriptografia do jogo no `config.yaml` do SLSsteam e então entrega o jogo ao Steam. O que acontece depois depende de **Configurações → AT0-M → Iniciar download com o Steam**:

- **Início automático** — o Steam começa a baixar na hora.
- **Adicionar apenas** — o jogo é adicionado à sua biblioteca; clique em *Instalar* no Steam quando quiser.
- **Perguntar sempre** — o ASSella pergunta a cada vez.

O Steam então baixa, atualiza e verifica o jogo sozinho, exatamente como um jogo que você possui. Se um jogo só tiver arquivos de Windows, o ASSella oferece forçar o Proton para ele.

Quer saber o que acontece por baixo, ou o que cada configuração do AT0-M faz? Veja **[AT0-M](/at0m-guide)** e **[Plugins](/plugins)**.

::: tip Também pelo Modo Jogo e pelo navegador
A mesma biblioteca do AT0-M é compartilhada com o [Uran](/uran) (plugin do Decky, Modo Jogo) e com o [Epsilon](/epsilon) (um botão *Adicionar ao at0-m* nas páginas da Steam Store e do SteamDB).
:::

---

## Solução de problemas

::: details "Steam" está acinzentado no diálogo de método de download
O AT0-M precisa do SLSsteam e dos plugins. Abra **Configurações → AT0-M**, ative **Ativar plugins** e implante os plugins, depois veja **Configurações → Saúde** para algo marcado em vermelho.
:::

::: details Alguns depots aparecem como ausentes ou "não estão no Hubcap"
O Hubcap ainda não tem a chave de descriptografia desse depot. Baixe o resto; depois use **Obter chaves novamente** (aba Depots, AT0-M) ou **Obter novamente** (aba Info, ASSella) para pegar as chaves novas.
:::

::: details O jogo não aparece no Steam
Reinicie o Steam. Nos jogos AT0-M, o Steam precisa ter sido iniciado com o SLSsteam ativo (veja o [Guia de instalação](/install)).
:::
