# Steam preso na tela de carregamento no Modo Jogo? (Guia de recuperação pelo TTY)

Se o seu Steam não para de reiniciar ou nunca entra no Modo Jogo, e você tem usado o SLSsteam, as chances são grandes de que o SLSsteam seja o culpado. Acontece, tem conserto, e você não vai perder seus jogos.

Só que você não consegue consertar pelo Modo Jogo, porque o Modo Jogo é justamente o que está travado. Vamos usar um terminal de texto simples (chamado de **TTY**), e é mais fácil do que parece.

---

## Passo 1: Arranje um teclado

Você vai precisar digitar alguns comandos, então conecte um teclado USB.

::: tip Alternativa via SSH
Você também pode entrar por **SSH** no Steam Deck ou no PC a partir de outro computador ou dispositivo móvel, se tiver configurado SSH antes. Se estiver conectado por SSH, pule o Passo 2 e vá direto para o [Passo 3](#step-3-quick-fix-boot-to-desktop-mode-steamos).
:::

---

## Passo 2: Abra o TTY

1. Com o teclado conectado, pressione <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F3</kbd> ao mesmo tempo.
2. A tela deve mudar para uma tela preta com um pedido de login.
3. Se ficar em branco ou não acontecer nada, espere alguns segundos e tente <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F4</kbd>.
   - Dá para tentar até <kbd>F10</kbd> (<kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F3</kbd> até <kbd>F10</kbd>), pois o atalho de TTY varia entre distribuições e kernels.
   - Você pode sempre sair do TTY e voltar à sessão gráfica / Modo Jogo pressionando <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F1</kbd> ou <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F2</kbd>.

4. **Entre na sua conta**:
   - Usuário: no Steam Deck, geralmente é `deck`.
   - Senha: digite sua senha de usuário.

::: warning Senha invisível
Não se assuste quando nada aparecer enquanto digita a senha. O Linux esconde tudo (nem asteriscos nem pontos aparecem), mas ele está registrando as teclas. Só digite a senha e pressione <kbd>Enter</kbd>.
:::

::: details Nunca definiu uma senha de sudo/deck?
Se você nunca definiu uma senha, vai precisar de uma antes de conseguir entrar no TTY. Se tiver acesso ao Modo Desktop ou a uma janela de terminal, rode `passwd` para criar uma.
:::

---

## Passo 3: Correção rápida — iniciar no Modo Desktop (SteamOS) {#step-3-quick-fix-boot-to-desktop-mode-steamos}

Antes de tentar comandos manuais no TTY, o caminho mais rápido e fácil no **SteamOS / Steam Deck** é mudar direto para o **Modo Desktop**:

```bash
steamos-session-select plasma
```

Você **não** precisa rodar `sudo reboot` — isso já troca a sessão para o Modo Desktop na hora.

No **Modo Desktop**:
1. Abra o **Konsole** e rode o desinstalador do Headcrab (`reset2vanilla`) para remover o Headcrab e o SLSsteam:
   ```bash
   curl -fsSL "https://raw.githubusercontent.com/Deadboy666/h3adcr-b-modul3s/refs/heads/main/reset2vanilla.sh" | bash
   ```
2. Abra o **Steam** no Modo Desktop e confirme que ele carrega e funciona normalmente.
3. Com o Steam funcionando, você pode começar a configuração de novo pelo [Guia de instalação](/install).

---

## Passo 4: Alternativa — correções manuais no TTY (só se o Passo 3 falhar)

Use estes passos alternativos só se `steamos-session-select plasma` não funcionar (por exemplo, em distros Linux que não são SteamOS ou se o Modo Desktop também não iniciar).

### Opção A: Remover a pasta de runtime do SLSsteam

Isso remove a pasta de runtime do SLSsteam para o Steam iniciar sem hooks:

```bash
rm -rf ~/.local/share/SLSsteam
```

::: tip Sem notícia, boa notícia
Copie e rode o comando exatamente como está escrito. Nada será impresso quando der certo.
:::

Depois volte para sua sessão gráfica pressionando <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F1</kbd> (ou <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F2</kbd>) — não é preciso `sudo reboot`.

### Opção B: Rodar o script de reset direto no TTY

Se o Steam continuar travado depois da Opção A, rode o script `reset2vanilla` direto no TTY:

```bash
curl -fsSL "https://raw.githubusercontent.com/Deadboy666/h3adcr-b-modul3s/refs/heads/main/reset2vanilla.sh" | bash
```

### O que este script faz:
- Desfaz as mudanças que o Headcrab fez na forma como o Steam inicia e limpa os hooks do Headcrab/SLSsteam.
- Pode aparecer uma pergunta sobre remover o **Millennium**. Normalmente ele é pulado sozinho quando o script é enviado para o `bash`. Se você também tem o Millennium instalado, avise no Discord e nós te orientamos a remover separadamente.
- No **Bazzite**, o script também limpa arquivos legados e pede sua senha.

Ao terminar, volte para sua sessão gráfica com <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F1</kbd> (ou <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F2</kbd>), ou rode `steamos-session-select plasma` no SteamOS para entrar no Modo Desktop.

---

## O que esperar depois de corrigir

- **A primeira inicialização pode demorar**: o Steam pode precisar baixar de novo ou reparar alguns arquivos próprios legítimos. Confirme que está no Wi-Fi e dê uns minutos antes de achar que travou de novo.
- **Seus jogos e saves estão 100% seguros**: estes passos de recuperação só mexem em wrappers de injeção e hooks de inicialização; os jogos instalados, a biblioteca do Steam e os arquivos de save não são afetados.
- **Reinstalar o SLSsteam**: se quiser o SLSsteam de volta depois, espere até ele ter sido atualizado ou pergunte no canal da comunidade antes de reinstalar, para não cair no mesmo loop de inicialização.
