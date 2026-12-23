# Fazer downgrade de um jogo

Às vezes uma atualização do jogo quebra mods, saves ou o desempenho, e você quer a versão antiga de volta. Isso se chama **rollback** ou **downgrade**. O ASSella oferece três formas de fazer isso.

::: tip Termos que você vai ver
- **Build ID:** o número da versão do jogo inteiro (ex.: `23935869`).
- **Depot:** uma parte do jogo (arquivos do jogo, um idioma, uma trilha sonora…).
- **Manifest ID:** a versão exata de um depot (ex.: `4622465672933170056`). Uma build é um conjunto de manifestos, um por depot.
:::

---

## Forma 1: aba Builds (mais fácil)

1. Abra o jogo ([Detalhes do jogo](/game-details)) e vá para a aba **Builds**.
2. O ASSella carrega o histórico de patches do jogo do SteamDB. Ele lê o SteamDB diretamente; o **Byparr** (um auxiliar que passa pela verificação de bot do SteamDB) é apenas uma alternativa opcional, e a aba oferece instalá-lo se a rota direta estiver bloqueada.
3. Clique na build que você quer. Você verá os depots dessa build, com os instalados marcados.
4. Clique em **Baixar selecionados**.

O ASSella busca exatamente esses manifestos no Hubcap e baixa aquela versão. A build fica **fixada** automaticamente, para que a próxima verificação de atualização não desfaça seu rollback (veja [Fixar uma build](/guides/pin-build)).

---

## Forma 2: rollback manual (pelo SteamDB)

Use quando a aba Builds não carregar, ou quando você já tem os números em mãos.

![Rollback manual](/images/guide/manual-rollback.png)

**Encontrando os números no SteamDB:**

1. Acesse `steamdb.info/app/<AppID>/patchnotes/` e encontre a atualização para a qual quer voltar. Anote o **Build ID** dela.
2. Abra a página de **Depots** do jogo (`steamdb.info/app/<AppID>/depots/`) e clique no depot desejado (normalmente o depot principal do jogo).
3. Abra a aba **Manifests**. Ela lista todas as versões daquele depot com uma data. Escolha a que corresponde à data da build escolhida e copie o **Manifest ID**.

**No ASSella:**

1. Aba **Builds** → **Manual** (ou **Rollback manual / manifesto**).
2. Escolha o **Depot de destino** e informe o **Build ID de destino** e o **Manifest ID de destino**.
3. Deixe **Fixar build** marcado para que o ASSella não atualize o jogo de novo.
4. Clique em **Iniciar rollback**.

Repita para outros depots, se o jogo tiver mais de um que mudou.

---

## Forma 3: importar um arquivo (.zip / .lua / .manifest)

Se alguém te passou os arquivos de uma versão específica, ou se você os salvou antes:

1. Arraste o arquivo **`.zip`**, **`.lua`** ou **`.manifest`** (ou uma pasta com eles) para a janela principal do ASSella.
2. O ASSella lê o arquivo e mostra o jogo, os depots e a build que ele contém.
3. Confirme e baixe como de costume.

Pacotes do Hubcap que o ASSella já baixou ficam em `~/.local/share/ACCELA/hubcap_manifests/`.

---

## Fazer downgrade de jogos AT0-M

Jogos do AT0-M são baixados pelo Steam, então o rollback funciona um pouco diferente. Você usa a mesma aba Builds ou o diálogo de rollback manual, mas por baixo:

1. O ASSella coloca os **arquivos de manifesto** antigos na pasta `depotcache` do Steam.
2. Ele grava esses IDs de manifesto na seção **`ManifestIds`** do `config.yaml` do SLSsteam. O SLSsteam então faz o Steam pedir *aquela* versão em vez da mais recente.
3. O Steam baixa a versão antiga.

Essas entradas em `ManifestIds` também seguram o Steam naquela versão: ele não atualiza esses depots até você remover a fixação. Desligar **Fixar build** na aba Info remove essas entradas, e o Steam volta a atualizar o jogo para a versão mais recente.

::: warning
Seus arquivos de save não voltam no downgrade. Saves feitos em uma versão mais nova às vezes não abrem em uma mais antiga, então faça um backup antes.
:::
