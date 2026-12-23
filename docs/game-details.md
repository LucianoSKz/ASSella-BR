# Detalhes do jogo

Clique em qualquer jogo na [Biblioteca](/library) para abrir os detalhes dele. O cabeçalho mostra a arte do jogo, o tamanho em disco, a build instalada e um atalho para o **SteamDB**. As abas abaixo mudam conforme o jogo: jogos do AT0-M ganham a aba **Depots**, jogos com mods baixados ganham **Workshop**.

---

## Info {#info}

![Aba Info (jogo gerenciado pelo ASSella)](/images/guide/details-info-assella.png)

- **Branch e build** (menu suspenso) — qual branch o jogo segue e a build atual. Trocar de branch baixa a build desse branch.
- **Botão de ação principal** — muda conforme o estado do jogo:
  - **Atualizar** quando existe uma build mais nova,
  - **Verificar arquivos** para conferir os arquivos instalados,
  - **Obter novamente** quando faltam dados de manifesto ou de chaves do jogo,
  - **Verificar build fixada** enquanto a build estiver fixada.
- **Abrir pasta** — abre a pasta de instalação (e mostra em qual biblioteca ela está).
- **Fixar build** — congela o jogo na build atual: o Atualizar tudo e as verificações de atualização deixam ele de lado. [Como a fixação funciona](/guides/pin-build).
- **Atualizar tudo** — inclui ou exclui este jogo do **Atualizar tudo** da tela principal.
- **Desinstalar** — *Padrão* remove o jogo; *Avançado* permite escolher o que mais vai junto. [Guia de desinstalação](/guides/uninstall).
- **Online**
  - **SLSonline** — dá ao jogo um Fake AppID (480, *Spacewar*) para que o multijogador e os lobbies do Steam funcionem com amigos.
  - **Netsock** — correção de Steam Networking Sockets para jogos que desconectam no Proton. Precisa do SLSonline.
  - **Bypass** — ignora um launcher de terceiros e inicia o executável real do jogo. Não pode ficar ligado junto com o Netsock. [Guia de bypass do launcher](/guides/launcher-bypass).
- **Gerenciado por** — se é o ASSella ou o Steam (AT0-M) que atualiza o jogo, com **Mover para o AT0-M** / **Mover para o ASSella** para alternar.

![Aba Info (jogo do AT0-M)](/images/guide/details-info-atom.png)

Nos jogos do AT0-M é o Steam que cuida das atualizações, por isso o seletor de branch, a verificação e o Atualizar tudo ficam desativados.

---

## Depots (jogos do AT0-M)

![Aba Depots](/images/guide/details-depots.png)

O que este jogo tem na configuração do SLSsteam, em três listas:

- **AppIDs e licenças** (`AdditionalApps`) — o jogo e cada DLC.
- **Depots registrados** (`AdditionalDepots`) — os depots que o Steam pode baixar.
- **Chaves de descriptografia AES** (`DecryptionKeys`) — as chaves que os desbloqueiam.

**Ver** é somente leitura. **Editar** liga os interruptores — desligar um app também desliga os depots dele — e depois **Salvar** grava as mudanças. **Obter chaves novamente** pergunta ao Hubcap de novo pelas chaves que faltavam e oferece DLCs que ficaram disponíveis. Depots compartilhados com outros jogos continuam protegidos. Para jogos em que você só tem o jogo base, veja o [Modo somente DLC](/guides/dlc-only).

---

## Builds

O histórico de patches do jogo no SteamDB. Escolha uma build anterior para ver os depots dela e clique em **Baixar selecionados** para fazer rollback, ou em **Manual** para informar um manifesto na mão.

O ASSella lê o SteamDB diretamente. O **Byparr** (um auxiliar que passa pela verificação de bot do SteamDB) é **opcional**: ele só é usado como reserva, por exemplo para carregar o histórico completo. Se a rota direta estiver bloqueada na sua rede, a aba oferece instalá-lo. Passo a passo: [Fazer downgrade de um jogo](/guides/downgrade).

---

## Ferramentas

![Aba Ferramentas](/images/guide/details-tools.png)

- **DRM e emulação**
  - **Steamless** (Python ou .NET) — remove o invólucro de DRM SteamStub do executável do jogo.
  - **Aplicar / remover Goldberg** — troca pelo emulador Steam do Goldberg para jogar offline.
- **Depots e instalação**
  - **Depots: Selecionar** — escolha quais depots este jogo mantém (**Redefinir** volta ao padrão).
  - **Corrigir instalação** — repara a instalação e faz o Steam verificá-la.
  - **Desktop** — adiciona o jogo ao menu de aplicativos com o ícone do SteamGridDB; o atalho inicia o jogo pelo Steam. Clique de novo (**Área de trabalho: Remover**) para remover. Apenas jogos Linux gerenciados pelo ASSella. Para fazer isso em todo download novo, ative **Configurações → Downloads → Criar um atalho na área de trabalho após instalar**.
- **Links da loja e utilitários** — **Abrir loja**, **Abrir SteamDB**, **Copiar App ID**, **Copiar caminho**.
- **Mover DLC para DlcData (Avançado)** — mapeia os direitos das DLCs para o AppID do jogo na seção `DlcData` do SLSsteam para contornar o limite de 64 DLCs do Steam. Veja o [guia do Modo somente DLC](/guides/dlc-only).

---

## Tickets

![Aba Tickets](/images/guide/details-tickets.png)

Tickets de propriedade do SLSsteam para este jogo. Arraste um `.yaml` de ticket para a caixa, procure um arquivo ou cole o texto em base64. **Verificar status do ticket** confere; **Excluir ticket** remove.

---

## Workshop

::: warning Descontinuado
O antigo downloader de Workshop não funciona mais de forma confiável e vem desativado por padrão. Use o [AT0-M](/at0m-guide) em vez disso: inscreva-se nos mods pelo Steam e o Steam baixa e atualiza eles para você.
:::

Se você reativar o downloader antigo (**Configurações → Avançado**), esta aba lista os mods instalados do jogo e atualiza os desatualizados.
