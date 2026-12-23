# Uran (Plugin do Decky)

<img width="100%" alt="Banner do plugin Uran do Decky" src="https://github.com/user-attachments/assets/b664f362-4412-4bb6-9924-6121a6eecb10" style="border-radius: 8px; margin-bottom: 1.5rem;" />

O **Uran** é o plugin complementar oficial do [Decky Loader](https://github.com/SteamDeckHomebrew/decky-loader) para o [ASSella](https://github.com/LucianoSKz/ASSella-BR) e o [SLSsteam](https://github.com/AceSLS/SLSsteam).

Ele traz toda a potência do modo **AT0-M** (download nativo do Steam) do ASSella direto para o Modo Jogo do SteamOS. Pesquise jogos, injete chaves de depots, gerencie DLCs e aplique correções de multijogador direto do Menu de Acesso Rápido do seu Steam Deck ou da própria página da Loja do Steam.

---

## Qual configuração é a sua?

::: tip Caminho 1: Já usa o ASSella Desktop?
Se você já instalou e configurou o ASSella no seu Steam Deck ou PC Linux, **você já está praticamente pronto!**
- O Uran detecta e lê automaticamente o `config.yaml` existente do SLSsteam.
- O Uran compartilha automaticamente sua chave de API do Hubcap com o ASSella e com os plugins do AT0-M (a chave mais nova vence).
- Os jogos injetados e os itens da biblioteca ficam perfeitamente sincronizados entre o ASSella e o Uran (`plugin_library.json`).

**Pule direto para [Instalação pelo Decky Loader](#installation-via-decky-loader).**
:::

::: info Caminho 2: Começando do zero no Steam Deck?
Se você está começando em um Steam Deck limpo, sem o ASSella instalado:
1. **Instale o Decky Loader**: se ainda não tem, instale o Decky Loader em [decky.xyz](https://decky.xyz/).
2. **Instale o SLSsteam (Headcrab)**: o SLSsteam é necessário para gerenciar chaves de descriptografia e manifestos. Siga nosso [guia de configuração do Headcrab](/install#_3-reset-steam-to-vanilla) para instalar o SLSsteam.
3. **Obtenha uma chave de API do Hubcap Manifest**: pegue sua chave gratuita em [hubcapmanifest.com](https://hubcapmanifest.com/) (veja o [guia da chave do Hubcap](/install#_1-get-your-hubcap-manifest-api-key)).
:::

::: info Uma chave do Hubcap para tudo
ASSella, Uran, Epsilon e os plugins do AT0-M compartilham uma única chave de API do Hubcap. Ela fica em
`~/.config/SLSsteam/katamari.conf.lua` (seção `hubcap`), que os plugins leem.
Sempre que a chave mudar em algum lugar, a **mais nova vence** e é copiada para os outros na
próxima vez que cada app olhar para ela. No ASSella, isso é o botão **Sincronização AT0-M** em
**Configurações → Provedores → Hubcap**.
:::

---

## Gerenciar o Uran pelo ASSella

O ASSella tem uma página **Companheiros** em **Configurações** com uma aba para o Uran:

- **Ainda não instalado?** Informa se o Decky Loader está presente e dá links para este guia e para as releases do Uran.
- **Instalado:** mostra a versão instalada, um botão **Verificar atualizações** e um link de volta para este guia.
- **Configurações:** as mesmas opções do Uran (busca de DLCs, botão da loja, notificações, rota do Hubcap). As mudanças são gravadas direto no arquivo de configurações do próprio Uran, então Uran e ASSella sempre concordam.

O ASSella encontra o Uran onde quer que o Decky Loader guarde seus plugins (ele lê o arquivo de serviço do próprio Decky), então locais personalizados do Decky também funcionam.

---

::: tip Plugins
O Uran adiciona jogos do jeito AT0-M, então depende dos mesmos [plugins](/plugins) que o ASSella instala (SpaceBunny, Styx, Lobster, Lettuce). Veja [AT0-M](/at0m-guide) para entender como o download funciona por baixo.
:::

## Instalação pelo Decky Loader {#installation-via-decky-loader}

O Uran é distribuído como um zip de plugin pré-empacotado que você instala direto pelo instalador manual embutido no Decky Loader.

### Passo 1: Baixe o ZIP do plugin

Baixe o `Uran.zip` mais recente nas releases oficiais do GitHub:

**[Baixar o Uran.zip nas releases do GitHub](https://github.com/niwia/Uran/releases)**

Salve o `Uran.zip` na pasta `Downloads` do seu Steam Deck (ou em qualquer pasta acessível).

### Passo 2: Instale pelas configurações do Decky Loader

Você pode fazer isso no **Modo Jogo** ou no **Modo Desktop** (pelo Modo Big Picture do Steam):

1. Abra o menu do Decky Loader pressionando o **botão do Menu de Acesso Rápido** (`...`) no seu Steam Deck e navegue até o ícone do **Plug**.
2. Selecione **Configurações (ícone de engrenagem)** no topo do menu do Decky.
3. Vá para a aba **Desenvolvedor** na barra lateral esquerda.
4. Role até **"Instalar plugin a partir de ZIP"** (ou *Instalação manual de plugin*).
5. Navegue pelo sistema de arquivos e selecione o `Uran.zip` que você baixou.
6. Confirme a instalação. O Decky Loader vai extrair e ativar o Uran na hora!

::: tip Dica para o Modo Desktop
Se você está no Modo Desktop, não precisa voltar ao Modo Jogo só para instalar plugins. Basta abrir o **Modo Big Picture do Steam** (o ícone no canto superior direito do Steam), abrir o Decky Loader e instalar o ZIP nas configurações de desenvolvedor do Decky.
:::

---

## Configuração inicial

Depois de instalar, abra o menu do Decky (`...`), selecione o plugin Uran e vá para a aba **Configurações**.

### 1. Inserir a chave de API do Hubcap (configuração por QR no celular)

Digitar uma chave de API longa com o teclado virtual do Steam Deck pode ser cansativo. O Uran inclui um servidor de configuração na rede local para você colar a chave pelo celular ou PC:

1. No Uran, vá para a aba **Configurações** e procure a seção **Chave de API do Hubcap**.
2. Selecione **Configurar via QR Code**. Um QR code aparecerá na tela do seu Steam Deck.
3. Confirme que o celular está no mesmo Wi-Fi do Steam Deck e escaneie o QR code com a câmera do celular.
4. Uma página web segura, protegida por token e servida pelo próprio Steam Deck, abrirá no navegador do celular.
5. Cole sua chave de API do Hubcap e toque em **Salvar chave**.
6. O Uran valida a chave no Hubcap, grava na configuração compartilhada do ASSella e fecha a página no celular.

::: info Já usa o ASSella?
Se sua chave do Hubcap já está configurada no ASSella, o Uran a lê automaticamente. Você vê na hora seu nome de usuário, a cota diária restante e a data de expiração da chave na aba Configurações.
:::

### 2. Configuração de bypass de ISP e rota

Algumas operadoras (ISPs) ou firewalls regionais bloqueiam ou limitam o acesso a `hubcapmanifest.com`. O Uran tem um fallback automático de Edge Proxy para garantir downloads confiáveis:

Em **Configurações &rarr; Conexão com o Hubcap**, escolha sua rota preferida:

- **Automático (Recomendado)**: tenta conectar direto ao Hubcap primeiro. Se a conexão tiver falhas de transporte (bloqueio de DNS, reset de conexão ou interceptação TLS), tenta de novo automaticamente pelo Cloudflare Edge Proxy.
- **Somente Edge proxy**: força todas as requisições de API pelo proxy. Ideal se sua operadora bloqueia o Hubcap por padrão.
- **Somente direto**: desliga completamente o fallback do proxy.

Clique em **Testar conexão** a qualquer momento para testar o alcance das duas rotas.

---

## Como instalar jogos (2 formas)

O Uran oferece duas formas simples de buscar, registrar e enfileirar jogos no Steam.

### Método 1: o botão dentro da página da Loja do Steam

O Uran pode injetar um botão **"Injetar com o Uran"** direto na página oficial da Loja do Steam no Modo Jogo. Você navega pela Loja do Steam normalmente e instala títulos com um clique.

#### Ativando a depuração CEF (necessária para o botão da loja)
Para o Uran conversar com o webview da Loja do Steam, a porta de depuração do Chrome Embedded Framework (CEF) do Steam precisa estar ativada:

1. Abra o menu do Decky Loader (`...`) &rarr; selecione **Configurações (ícone de engrenagem)**.
2. Vá para a aba **Desenvolvedor**.
3. Ligue **Ativar depuração CEF**.
4. *(Opcional / Alternativa)* Nas Configurações do Steam &rarr; **Sistema**, ative o **Modo desenvolvedor** e depois, no novo menu **Desenvolvedor** lá embaixo, ative **Depuração remota CEF**.
5. Reinicie o Steam Deck se for solicitado.

#### Usando o botão da loja:
1. Abra a **Loja do Steam** no Modo Jogo e navegue até a página de qualquer jogo.
2. Quando a página carregar, veja o botão de ação do Uran injetado junto às opções de compra da loja.
3. Clique no botão para buscar os manifestos, verificar as chaves de depots no Hubcap, gravar a configuração no SLSsteam de forma atômica e enfileirar o jogo para download na sua biblioteca do Steam.

::: tip Status do botão da loja
Você pode conferir se a depuração CEF está ativa a qualquer momento em **Configurações do Uran &rarr; Status da Loja do Steam**. Ele mostra se a porta de depuração CEF (8080–8082) está aberta e exibe os logs de diagnóstico das injeções recentes.
:::

---

### Método 2: aba Search (Pesquisar) do plugin

Se preferir pesquisar direto, sem abrir o webview da Loja do Steam:

1. Pressione o botão de Acesso Rápido (`...`) e abra o **Uran**.
2. Selecione a aba **Pesquisar**.
3. Digite o nome de um jogo ou informe o **Steam AppID** exato (ex.: `1245620` para Elden Ring).
4. Selecione o jogo nos resultados para ver metadados e depots.
5. Toque em **Injetar jogo**. O Uran vai:
   - conectar ao Hubcap para baixar o pacote de manifestos e as chaves de descriptografia;
   - analisar as definições de depots respeitando comentários (ignorando depots marcados como sem chave);
   - registrar atomicamente os depots e chaves no `config.yaml`;
   - enviar um sinal de recarga instantânea para `/tmp/SLSsteam.API` (`RELOAD`);
   - extrair os arquivos de manifesto para o `depotcache/` do Steam.
6. Abra sua Biblioteca do Steam &rarr; o jogo já está registrado e pronto para baixar!

---

## Gerenciamento da biblioteca AT0-M

A aba **AT0-M** é o centro de gerenciamento dos jogos registrados pelo modo AT0-M.

### Visão geral instantânea dos jogos
- Veja todos os jogos injetados, o status atual de instalação e o tamanho em disco.
- Selecione qualquer jogo para abrir a página de gerenciamento dele.
- Os metadados ficam em cache local em disco com um TTL, para que as páginas dos jogos abram na hora e só sejam atualizadas em segundo plano quando necessário.

### Chaves individuais de DLCs
- O AppID do jogo base sempre é registrado.
- Toda DLC disponível aparece com uma opção de ligar/desligar.
- **Zero sobras**: desligar uma DLC remove exatamente os depots e as chaves de descriptografia que aquela DLC trouxe — mantendo seu `config.yaml` limpo e evitando erros de `DepotWithoutKey` no Steam.

### Atualizar chaves e depots
Se um jogo recém-lançado não tinha chaves de descriptografia para certos depots quando você injetou, basta tocar em **Atualizar chaves e depots**. O Uran consulta o Hubcap de novo, busca as chaves recém-publicadas e registra os depots correspondentes na sua configuração em uma única passada atômica.

### Desinstalação limpa
Precisa liberar espaço ou remover um título? O Uran oferece uma desinstalação segura e completa:
1. Abra o jogo na aba **AT0-M** e selecione **Desinstalar jogo**.
2. O Uran confirma a ação e limpa com segurança:
   - a pasta de instalação e os arquivos do jogo;
   - os metadados do Steam (`appmanifest_<appid>.acf`, `downloading/`, `temp/`);
   - o prefixo do Proton (`compatdata/<appid>/`);
   - todas as referências no `config.yaml` e no `plugin_library.json`.
   - *Nota: redistribuíveis do Steamworks compartilhados são preservados com segurança para outros jogos.*

---

## Integrações por jogo explicadas

Cada página de jogo na aba AT0-M tem uma seção **Integrações** para ativar patches de multijogador e compatibilidade com um clique:

| Integração | O que faz | Quando usar |
| :--- | :--- | :--- |
| **SLSonline** | Mapeia a identidade de rede do jogo para o *Spacewar* (AppID `480`) via `FakeAppIds`. | Use em jogos com multijogador peer-to-peer ou lobbies online do Steamworks com amigos. |
| **NetSock** | Aplica um patch de compatibilidade de Steam Networking Sockets via opções de inicialização com `LD_AUDIT`. | Use em jogos que desconectam ou falham no handshake do lobby multijogador no Wine/Proton. |
| **EOS Proxy** | Injeta uma DLL de proxy dos Epic Online Services no prefixo do jogo. | Use em títulos que exigem autenticação dos Epic Online Services ou matchmaking de crossplay. |
| **EOS + NetSock** | Ativa ao mesmo tempo o proxy EOS e os patches NetSock. | Use em jogos que dependem dos dois: crossplay via Epic Online Services e rede de sockets do Steam. |

---

## Hooks no menu "Gerenciar" da Biblioteca do Steam

O Uran se integra direto aos menus de contexto nativos do Steam. Na sua Biblioteca do Steam, selecione qualquer jogo, clique no ícone de **Engrenagem (Gerenciar)** (ou pressione `Menu` &rarr; `Gerenciar`) e você encontrará atalhos do Uran:

- **Por que não está baixando?**: roda um diagnóstico instantâneo na sua configuração do SLSsteam, nos arquivos de manifesto e nas chaves de depots, explicando exatamente o que impede o Steam de concluir o download.
- **Adicionar / Remover FakeAppId (480)**: atalho rápido para ativar/desativar o multijogador Spacewar do SLSonline sem abrir o plugin.
- **Buscar DLCs**: escaneia o Hubcap em busca de DLCs recém-adicionadas e oferece adicioná-las.
- **Buscar / Atualizar manifesto**: baixa as versões mais recentes dos manifestos no Hubcap e atualiza o cache de depots do Steam.
- **Remover manifestos fixados**: limpa quaisquer IDs de manifesto fixados no `config.yaml`.

---

## Solução de problemas e perguntas frequentes

::: details O botão "Injetar com o Uran" não aparece nas páginas da Loja do Steam
1. Confirme que a depuração CEF está ligada em Configurações do Decky Loader &rarr; **Desenvolvedor** &rarr; **Ativar depuração CEF**.
2. Reinicie o Steam Deck para garantir que o Steam iniciou com `--cef-enable-debugging`.
3. Veja **Configurações do Uran &rarr; Status da Loja do Steam**: ele informa se as portas 8080–8082 estão abertas e mostra os logs de injeção recentes.
4. Se a Valve atualizou recentemente o layout da Loja do Steam, a posição do botão pode ser ajustada em uma futura versão do Uran. Enquanto isso, você sempre pode usar a aba **Pesquisar** dentro do plugin!
:::

::: details "Connection Failed" ou "Route Blocked" ao testar o Hubcap
1. Vá em **Configurações &rarr; Conexão com o Hubcap**.
2. Mude a rota de *Automático* para **Somente Edge proxy**.
3. Toque em **Testar conexão**. O Cloudflare Edge Proxy contorna o filtro de DNS da operadora e quedas regionais de conexão.
4. Verifique sua conexão com a internet e se sua chave de API do Hubcap é válida.
:::

::: details O Steam mostra "Depot without key" ou o download pausa
- O Uran filtra automaticamente depots que não têm chaves de descriptografia válidas no Hubcap.
- Se um download pausar, use a engrenagem da Biblioteca do Steam &rarr; **Gerenciar &rarr; Por que não está baixando?** para inspecionar o status exato do depot.
- Toque em **Atualizar chaves e depots** na aba AT0-M para ver se chegaram chaves novas.
:::

::: details Preciso reiniciar o Steam depois de injetar um jogo?
Não! O Uran grava as mudanças de forma atômica no `config.yaml` e transmite na hora um sinal `RELOAD` para `/tmp/SLSsteam.API`. O SLSsteam aplica as mudanças de configuração instantaneamente, sem precisar reiniciar o Steam.
:::

---

## Atualizações

O Uran acompanha novas releases do GitHub. Vá em **Configurações &rarr; Verificar atualizações** no Uran, ou em **Configurações &rarr; Companheiros &rarr; Uran &rarr; Verificar atualizações** no ASSella, para comparar sua versão instalada com a release mais recente.

Quando houver uma atualização disponível, você pode atualizar direto pelo gerenciamento de plugins do Decky Loader ou baixar o `Uran.zip` novo da release.
