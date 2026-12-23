# Fixar uma build

**Fixar** congela um jogo na versão que você tem agora. Use quando uma atualização quebraria seus mods, ou depois de fazer [downgrade](/guides/downgrade) de um jogo.

Ative com **Fixar build** na [aba Info](/game-details#info) do jogo. O bloco mostra **Ativo** enquanto o jogo está fixado. Um rollback fixa o jogo para você.

## Jogos gerenciados pelo ASSella

- O ASSella trata o jogo como **atualizado**, sejam quais forem as builds novas.
- Ele sai do **Atualizar tudo** (o bloco de Atualizar tudo muda para *Excluir* e fica bloqueado).
- O ASSella guarda uma cópia do pacote de manifestos da versão atual (`accela_fetch_<appid>_build_<build>.zip`), para poder fazer **Verificar build fixada** depois, mesmo depois de saírem versões mais novas.

Desligue **Fixar build** para permitir atualizações de novo. O jogo volta para o Atualizar tudo.

## Jogos AT0-M

É o Steam que atualiza os jogos do AT0-M, então a fixação precisa barrar o *Steam*:

- O ASSella grava as versões atuais dos depots do jogo na seção **`ManifestIds`** do `config.yaml` do SLSsteam.
- O SLSsteam então faz o Steam pedir exatamente aquelas versões, e o Steam não tem nada novo para baixar.

Desligue **Fixar build** para remover essas linhas de `ManifestIds`. O Steam volta a atualizar o jogo normalmente na próxima verificação.

::: tip Jogos somente DLC
Fixar um jogo em que você só adiciona DLCs raramente é necessário e pode impedir o rastreamento de DLCs. O ASSella pergunta antes de fazer isso.
:::

::: tip Mover um jogo fixado
Quando você move um jogo fixado para o AT0-M, o ASSella leva a fixação junto como `ManifestIds`, então o jogo continua na sua versão. O lote "mover para AT0-M" do **Atualizar tudo** pula jogos fixados de propósito.
:::
