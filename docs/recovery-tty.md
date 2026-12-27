# Steam preso na tela de carregamento no Modo Jogo? (Guia de recuperação pelo TTY)

Se o seu Steam não para de reiniciar ou nunca entra no Modo Jogo, e você tem usado o SLSsteam, as chances são grandes de que o SLSsteam seja o culpado. Acontece, tem conserto, e você não vai perder seus jogos.

Só que você não consegue consertar pelo Modo Jogo, porque o Modo Jogo é justamente o que está travado. Vamos usar um terminal de texto simples (chamado de **TTY**), e é mais fácil do que parece.

---

## Passo 1: Arranje um teclado

Você vai precisar digitar alguns comandos, então conecte um teclado USB.

::: tip SSH Alternative
You can also **SSH** into the Steam Deck or PC from another computer or mobile device if you configured SSH beforehand. If connected via SSH, you can skip Step 2 and jump straight to [Step 3](#step-3-quick-fix-boot-to-desktop-mode-steamos).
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

::: details Never set a sudo/deck password?
If you never set a password, you will need one before you can log in to a TTY. If you can access Desktop Mode or a terminal window, run `passwd` to create one.
:::

---

## Step 3: Quick Fix — Boot to Desktop Mode (SteamOS)

Before trying manual TTY commands, the fastest and easiest way out on **SteamOS / Steam Deck** is to switch directly into **Desktop Mode**:

```bash
steamos-session-select plasma
```

You do **not** need to run `sudo reboot` — this immediately switches your session to Desktop Mode.

Once in **Desktop Mode**:
1. Open **Konsole** and run the Headcrab uninstaller (`reset2vanilla`) to remove Headcrab and SLSsteam:
   ```bash
   curl -fsSL "https://raw.githubusercontent.com/Deadboy666/h3adcr-b-modul3s/refs/heads/main/reset2vanilla.sh" | bash
   ```
2. Launch **Steam** in Desktop Mode and confirm it loads and works normally.
3. Once Steam is verified working, you can start the setup over again from the [Installation Guide](/install).

---

## Step 4: Fallback — Manual TTY Fixes (Only If Step 3 Fails)

Only use these fallback steps if `steamos-session-select plasma` does not work (for example, on non-SteamOS Linux distros or if Desktop Mode also fails to start).

### Option A: Remove the SLSsteam Runtime Folder

This removes the SLSsteam runtime folder so Steam can boot vanilla without hooks:

```bash
rm -rf ~/.local/share/SLSsteam
```

::: tip No News is Good News
Copy and run the command exactly as written. Nothing will print when it succeeds.
:::

Then return to your graphical session by pressing <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F1</kbd> (or <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F2</kbd>) — no `sudo reboot` needed.

### Option B: Run the Reset Script Directly in TTY

If Steam is still stuck after Option A, run the `reset2vanilla` script directly in the TTY:

```bash
curl -fsSL "https://raw.githubusercontent.com/Deadboy666/h3adcr-b-modul3s/refs/heads/main/reset2vanilla.sh" | bash
```

### What this script does:
- Undoes the changes Headcrab made to how Steam launches and cleans up Headcrab/SLSsteam hooks.
- You may see a prompt asking about removing **Millennium**. It will usually skip past it on its own when piped into `bash`. If you also have Millennium installed, let us know on Discord and we will walk you through removing it separately.
- On **Bazzite**, the script also cleans up legacy files and asks for your password.

Once finished, switch back to your graphical session with <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F1</kbd> (or <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F2</kbd>), or run `steamos-session-select plasma` on SteamOS to enter Desktop Mode.

---

## What to Expect After Fixing It

- **First launch can be slow**: Steam may need to re-download or repair a few of its own genuine files. Ensure you are connected to Wi-Fi and give it a few minutes before assuming it is stuck again.
- **Your games and saves are 100% safe**: These recovery steps only touch launcher injection wrappers and hooks; your installed games, Steam library, and save files are completely unaffected.
- **Reinstalling SLSsteam**: If you want SLSsteam back afterwards, wait until it has been updated or ask in the community channel before reinstalling, so you don't land right back in the same boot loop.
