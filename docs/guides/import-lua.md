# Traga seu próprio .lua

Já tem os arquivos de algum jogo? Você pode instalá-lo a partir deles, sem precisar pesquisar. O ASSella entende três tipos de arquivo:

| Arquivo | O que tem dentro |
| :--- | :--- |
| **`.lua`** | O **AppID** do jogo, os **depots** dele e as **chaves de descriptografia** (às vezes também os manifest IDs). É a "receita". |
| **`.manifest`** | A **lista de arquivos** de um depot em uma versão exata. |
| **`.zip`** | Um pacote com um `.lua` e/ou arquivos `.manifest` dentro, como os que o Hubcap distribui. |

## O que você precisa

- **Arquivos .lua e .manifest juntos (ou um .zip com ambos):** tudo é local. O ASSella pode instalar sem pedir nada ao Hubcap.
- **Só um .lua:** o ASSella tem as chaves e busca os manifestos correspondentes no **Hubcap**. Você precisa de uma chave do Hubcap.
- **Só arquivos .manifest:** o ASSella tem a lista de arquivos, mas ainda precisa das chaves. Ele procura no cache de chaves e no Hubcap.

O ASSella também verifica se seu `.lua` está **desatualizado**, comparando os manifest IDs dele com os atuais do Steam, para você saber se vai instalar uma versão antiga.

---

## Forma 1: arrastar e soltar

1. Arraste o arquivo `.lua`, `.manifest` ou `.zip` para a janela principal do ASSella. Também dá para arrastar uma pasta com vários deles.
2. O ASSella lê o arquivo e mostra o jogo, os depots e a build.
3. Continue como um download normal: escolha o método (ASSella ou [AT0-M](/at0m-guide)) e depois os depots.

## Forma 2: Procurar LUA (vários jogos de uma vez)

1. Copie seus arquivos `.lua` para a pasta **cached_luas** do ASSella: `~/.local/share/ACCELA/cached_luas/`.
2. Abra a **Biblioteca**, clique no **botão redondo ⋯** no canto inferior direito e escolha **Procurar LUA**.
3. O ASSella lista todos os `.lua` encontrados que ainda não estão na sua biblioteca:
   - **Pronto (zip encontrado):** os manifestos já estão lá.
   - **Precisa buscar pela API:** os manifestos serão buscados no Hubcap.
4. Escolha **Importar selecionados** ou **Importar tudo**.

Os jogos importados entram na sua biblioteca, e você os baixa de lá como qualquer outro jogo. Eles também entram nas verificações de atualização.

::: tip Para onde vão os arquivos
O ASSella guarda os arquivos `.lua` em `cached_luas/`, os manifestos em `manifests/` e os pacotes do Hubcap em `hubcap_manifests/`, tudo dentro de `~/.local/share/ACCELA/`.
:::

::: details "Nenhum arquivo .lua novo encontrado"
Os arquivos `.lua` precisam estar diretamente dentro de `cached_luas/` e com o nome do AppID (por exemplo `1245620.lua`). Jogos que já estão na sua biblioteca são ignorados.
:::
