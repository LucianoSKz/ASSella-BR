# Epsilon (Ponte do navegador)

O **Epsilon** é um serviço em segundo plano leve e sem consumo em ociosidade para Linux e SteamOS. Junto com o script de navegador **Photar**, ele permite registrar jogos e chaves de descriptografia diretamente no **SLSsteam** e no **AT0-M** pelo site oficial da Loja do Steam e pelo SteamDB, com um único clique.

Ele foi feito para usuários de Linux desktop e donos de Steam Deck que navegam pela loja no Modo Desktop ou no PC, sem precisar abrir o Modo Jogo nem iniciar um aplicativo gráfico completo.

---

## Como funciona

O Epsilon e o Photar trabalham juntos sem você perceber:

- **Photar (script de navegador)**: um userscript de Tampermonkey / Violentmonkey que adiciona um botão **Adicionar ao at0-m** às páginas de jogos em `store.steampowered.com` e `steamdb.info`.
- **Epsilon (serviço do sistema)**: uma pequena ponte complementar, bem otimizada, que se comunica com segurança com sua instalação local do Steam e do SLSsteam na porta `1952`.
- **Consumo zero em ociosidade**: o Epsilon usa ativação por socket do systemd. O serviço consome **0% de CPU** e **0 MB de RAM** enquanto ocioso. Ele acorda sob demanda quando você clica no botão no navegador, executa a tarefa e desliga sozinho após 120 segundos sem uso.
- **Segurança estrita em localhost**: o Epsilon escuta exclusivamente em `127.0.0.1:1952`, verifica o cabeçalho Host para evitar ataques de DNS rebinding e restringe o CORS estritamente aos domínios oficiais da Loja do Steam e do SteamDB.

---

## Qual configuração é a sua?

::: tip Caminho 1: Já usa o ASSella ou o Uran?
Se você já tem o ASSella ou o plugin Uran do Decky configurado na sua máquina:
- O SLSsteam já está instalado e configurado.
- Sua chave de API do Hubcap já está salva, e o Epsilon a compartilha automaticamente (a chave mais nova vence).
- Os plugins interceptadores Lua necessários já estão implantados.

Você pode pular direto para **[Passo 1: Instalar o serviço Epsilon](#step-1-install-epsilon-service)**.
:::

::: info Caminho 2: Começando do zero no Linux ou no Steam Deck?
Se você está configurando um sistema limpo, sem o ASSella nem o Uran, faça primeiro estes pré-requisitos essenciais:
1. **Instale o SLSsteam (Headcrab)**: o SLSsteam é necessário para gerenciar chaves de descriptografia e manifestos. Siga nosso [guia de configuração do Headcrab](/install#_3-reset-steam-to-vanilla).
2. **Obtenha uma chave de API do Hubcap Manifest**: pegue sua chave gratuita em [hubcapmanifest.com](https://hubcapmanifest.com/) (veja o [guia da chave do Hubcap](/install#_1-get-your-hubcap-manifest-api-key)).
3. **Salve sua chave de API**: coloque a chave em `~/.config/assella-decky/settings.json`, no campo `"manifest_api_key"`, ou na seção `hubcap` de `~/.config/SLSsteam/katamari.conf.lua`.
:::

::: info Uma chave do Hubcap para tudo
ASSella, Uran, Epsilon e os plugins do AT0-M compartilham uma única chave de API do Hubcap. Ela fica em
`~/.config/SLSsteam/katamari.conf.lua` (seção `hubcap`), que os plugins leem.
Sempre que a chave mudar em algum lugar, a **mais nova vence** e é copiada para os outros na
próxima vez que cada app olhar para ela. No ASSella, isso é o botão **Sincronização AT0-M** em
**Configurações → Provedores → Hubcap**.
:::

---

## Instalar e gerenciar pelo ASSella (mais fácil)

Se você usa o ASSella, nem precisa do terminal. Abra **Configurações → Companheiros → Epsilon**:

- **Não instalado:** clique em **Instalar Epsilon**. O ASSella roda o mesmo instalador de uma linha mostrado abaixo e passa para a tela de status quando termina. **Guias** abre esta página.
- **Instalado:** você tem uma visão ao vivo:

  | Exibido | Significado |
  | :--- | :--- |
  | **Ponte** | *em execução*, *escutando (dormindo)* — esperando um clique, sem consumir nada — ou *desligada* |
  | **Versão** | Versão do Epsilon instalada |
  | **Atualização automática** | Se o timer diário do atualizador está ligado |
  | **Jogos adicionados (7 dias)** | Jogos adicionados pelo Photar nesta semana (falhas entre parênteses) |
  | **Último adicionado** | Quando chegou o último jogo |

- **Botões:** Atualizar, Reiniciar, Atualizar, Logs, Guias — além de **Instalar Photar**, **Reparar serviço** (recria as units do systemd) e **Desinstalar** (escolha manter ou apagar a pasta `~/epsilon`).
- **Configurações** no final: opções de DLC e rota do Hubcap, gravadas direto no arquivo de configurações do Epsilon.

O ASSella detecta o Epsilon pelas units de usuário do systemd, então uma pasta de instalação personalizada também é encontrada. Quando o ASSella roda como Flatpak, ele gerencia o Epsilon no host para você.

---

::: tip Plugins
O Epsilon adiciona jogos do jeito AT0-M, então depende dos mesmos [plugins](/plugins) que o ASSella instala. Veja [AT0-M](/at0m-guide) para entender como o download funciona por baixo.
:::

## Passo 1: Instalar o serviço Epsilon {#step-1-install-epsilon-service}

Você pode instalar o Epsilon com um único comando de terminal.

Abra um terminal (Konsole no Steam Deck) e rode:

```bash
curl -fsSL https://raw.githubusercontent.com/niwia/Uran/main/install_epsilon.sh | bash
```

### O que isso faz

1. Baixa os componentes leves do backend para `~/epsilon`.
2. Verifica se o python3 e as dependências necessárias estão disponíveis.
3. Roda automaticamente uma checagem de ambiente para confirmar que o SLSsteam, os plugins e sua chave do Hubcap estão presentes.
4. Gera e ativa o socket de usuário do systemd `epsilon.socket`, escutando em `127.0.0.1:1952`.

::: tip Diretório de instalação personalizado
Por padrão, o Epsilon instala em `~/epsilon`. Se preferir outra pasta dentro do seu diretório pessoal, passe-a como argumento:
```bash
curl -fsSL https://raw.githubusercontent.com/niwia/Uran/main/install_epsilon.sh | bash -s -- "$HOME/my_epsilon"
```
:::

---

## Passo 2: Instalar o script de navegador Photar

O Photar é o script de navegador que injeta o botão **Adicionar ao at0-m** no Steam e no SteamDB.

1. **Instale uma extensão de userscripts**:
   Instale o **Tampermonkey** ou o **Violentmonkey** no seu navegador:
   - [Tampermonkey para Firefox](https://addons.mozilla.org/en-US/firefox/addon/tampermonkey/)
   - [Tampermonkey para Chrome / Brave / Edge](https://chromewebstore.google.com/detail/tampermonkey/dhdgffkkebhmkfjojejmpbldmpobfkfo)

2. **Instale o script Photar**:
   Clique no link abaixo para instalar o userscript:

   **[Instalar o userscript Photar](https://raw.githubusercontent.com/niwia/Uran/main/photar/photar.user.js)**

3. Quando o Tampermonkey perguntar, clique em **Instalar**.

---

## Usando o Epsilon e o Photar

Depois de instalados, é só navegar pelos jogos no seu navegador:

### 1. Site da Loja do Steam

Acesse qualquer página de jogo em `https://store.steampowered.com/app/<id>/`.

- Um botão **Adicionar ao at0-m** aparece na barra de ações da fila, ao lado do botão de Lista de desejos, com o visual nativo do Steam.
- Clicar no botão registra o jogo no SLSsteam e busca as chaves de descriptografia em segundo plano.
- Depois de adicionado, ou se o jogo já estiver na sua biblioteca do Steam, o botão atualiza sozinho para **Na biblioteca**.
- Clicar em **Na biblioteca** permite buscar as chaves novamente ou reaplicar as configurações, se precisar.

### 2. Site do SteamDB

Acesse qualquer página de jogo em `https://steamdb.info/app/<id>/`.

- Um botão **Adicionar ao at0-m** aparece na linha de botões de ação.
- Jogos que já estão na sua configuração local do SLSsteam ou na biblioteca do Steam aparecem com bordas verdes e mostram **Na biblioteca**.

### 3. Detecção de pré-requisitos ausentes

Se a configuração do SLSsteam, os plugins Lua ou a chave de API do Hubcap estiverem faltando ou ainda não configurados:
- O botão detecta isso automaticamente e mostra a dica: `Setup required: SLSsteam, plugins, or Hubcap key missing. Click to open guide.`
- Clicar no botão abre um diálogo de confirmação oferecendo abrir este guia para você terminar a configuração.

---

## Gerenciando o serviço em segundo plano

Como o Epsilon roda como um serviço de usuário padrão do systemd, você pode gerenciá-lo com os comandos normais do `systemctl`:

### Ver o status do serviço e do socket

```bash
systemctl --user status epsilon.socket
```

### Ver os logs ao vivo

```bash
journalctl --user -u epsilon.service -f
```

### Parar o Epsilon temporariamente

```bash
systemctl --user stop epsilon.socket epsilon.service
```

### Reiniciar o Epsilon

```bash
systemctl --user restart epsilon.socket
```

### Atualizar o Epsilon pelo GitHub

O Epsilon pode ser mantido atualizado de várias formas:

1. **Atualizações automáticas diárias**:
   O instalador configura e ativa automaticamente um timer de usuário do systemd (`epsilon-updater.timer`) que verifica a branch main do GitHub em silêncio e aplica atualizações de código uma vez por dia, em segundo plano.

2. **Atualização manual com 1 comando**:
   Para puxar o código mais recente e recarregar a ponte na hora, rode:
   ```bash
   ~/epsilon/epsilon/update.sh
   ```
   Alternativamente, você pode rodar o instalador remoto via curl de novo a qualquer momento para atualizar os componentes no lugar:
   ```bash
   curl -fsSL https://raw.githubusercontent.com/niwia/Uran/main/install_epsilon.sh | bash
   ```

### Atualizar o script de navegador Photar

O Photar tem URLs de atualização automática embutidas do Tampermonkey (`@updateURL` e `@downloadURL`).
O Tampermonkey verifica o GitHub automaticamente em segundo plano e atualiza o Photar sempre que sai uma versão nova. Você também pode forçar uma verificação no painel do Tampermonkey em **Userscripts instalados &rarr; Verificar atualizações de scripts**.

### Desinstalar o Epsilon

No ASSella: **Configurações → Companheiros → Epsilon → Desinstalar**. Pelo terminal, para remover completamente o Epsilon, o timer do atualizador e o socket do systemd:

```bash
~/epsilon/epsilon/uninstall.sh
```

---

## Solução de problemas e códigos de erro

Quando falta um pré-requisito ou ocorre um erro durante a injeção, o botão no navegador mostra um **código de erro de 3 dígitos em vermelho** (como `501`, `502`, `401` ou `505`). Clicar no botão abre na hora a entrada de solução de problemas correspondente abaixo.

### Referência de códigos de erro

| Código | Causa | Resolução |
| :--- | :--- | :--- |
| **[401](#err-401)** | Chave de API do Hubcap ausente ou inválida | Salve sua chave de API do Hubcap no ASSella, no Uran ou no `katamari.conf.lua` |
| **[402](#err-402)** | Cota diária do Hubcap esgotada | Aguarde a renovação da cota diária ou melhore o plano no Hubcap |
| **[404](#err-404)** | Manifesto não encontrado no Hubcap | O pacote de manifestos do jogo não está disponível no Hubcap |
| **[429](#err-429)** | Limite de requisições do Hubcap atingido | Espere um pouco antes de pedir mais jogos |
| **[501](#err-501)** | SLSsteam offline ou inativo | Inicie o Steam com o SLSsteam ativo |
| **[502](#err-502)** | Plugins Lua do SLSsteam ausentes | Coloque seu plugin interceptador Lua em `~/.config/SLSsteam/plugins/` |
| **[503](#err-503)** | Plugins desativados na configuração do SLSsteam | Defina `Plugins: yes` em `~/.config/SLSsteam/config.yaml` |
| **[504](#err-504)** | `config.yaml` do SLSsteam não encontrado | Inicie o Steam com o SLSsteam uma vez para gerar a configuração |
| **[505](#err-505)** | Ponte Epsilon offline | Ative e inicie o `epsilon.socket` pelo systemctl |
| **[701](#err-701)** | Chaves de descriptografia não encontradas | Nenhum depot ou chave de depot candidato encontrado para este título |
| **[707](#err-707)** | Erro geral de injeção | Veja o log do daemon em `journalctl --user -u epsilon.service` |

---

<a id="err-401"></a>
### Erro 401: Chave de API do Hubcap ausente ou inválida

**Causa**: nenhuma chave de API do Hubcap está configurada no sistema, ou a chave expirou ou é inválida.

**Resolução**:
1. Pegue uma chave de API gratuita em [hubcapmanifest.com](https://hubcapmanifest.com/).
2. Salve sua chave de API usando um dos métodos abaixo:
   - Se usar ASSella / Uran: informe-a nas configurações do plugin, no campo de chave do Hubcap.
   - Se usar o Epsilon avulso: coloque-a em `~/.config/assella-decky/settings.json`:
     ```json
     {
       "manifest_api_key": "YOUR_KEY_HERE"
     }
     ```
   - Ou adicione direto na seção `hubcap` de `~/.config/SLSsteam/katamari.conf.lua`:
     ```lua
     hubcap = {
       api_key = "YOUR_KEY_HERE",
     }
     ```

---

<a id="err-402"></a>
### Erro 402: Cota diária do Hubcap esgotada

**Causa**: sua chave de API do Hubcap ultrapassou o limite diário de requisições (`can_make_requests: false` ou `daily_usage >= daily_limit`).

**Resolução**:
1. Aguarde o limite diário resetar à meia-noite UTC.
2. Veja sua cota e uso do plano atual em [hubcapmanifest.com/dashboard](https://hubcapmanifest.com/).

---

<a id="err-404"></a>
### Erro 404: Manifesto não encontrado no Hubcap

**Causa**: o Hubcap não tem dados de manifesto ou chaves de depots indexados para este AppID específico.

**Resolução**:
1. Verifique se o AppID é de um jogo base independente.
2. Veja se o jogo foi lançado há pouco e ainda não foi sincronizado com o repositório do Hubcap.

---

<a id="err-429"></a>
### Erro 429: Limite de requisições do Hubcap atingido

**Causa**: foram enviadas requisições demais à API do Hubcap em pouco tempo.

**Resolução**:
1. Espere de 30 a 60 segundos antes de clicar em injetar de novo.
2. Evite cliques rápidos e repetidos nas páginas da loja.

---

<a id="err-501"></a>
### Erro 501: SLSsteam offline ou inativo

**Causa**: o Steam está rodando normalmente sem a biblioteca `SLSsteam.so` carregada na memória, ou o SLSsteam não está instalado.

**Resolução**:
1. Confirme que o SLSsteam está instalado no seu ambiente Steam. Consulte o [guia do Headcrab](/install#_3-reset-steam-to-vanilla).
2. Inicie o Steam pelo script wrapper do SLSsteam ou pelo atalho do Desktop, para que o `LD_PRELOAD` injete o `SLSsteam.so`.
3. Se o Steam já estiver aberto, feche-o completamente e abra de novo pelo SLSsteam.

---

<a id="err-502"></a>
### Erro 502: Plugins Lua do SLSsteam ausentes

**Causa**: o diretório `plugins/` do SLSsteam não contém nenhum script `.lua` ativo.

**Resolução**:
1. Verifique a pasta de plugins do SLSsteam:
   - Nativo: `~/.config/SLSsteam/plugins/`
   - Flatpak: `~/.var/app/com.valvesoftware.Steam/.config/SLSsteam/plugins/`
2. Coloque ali o seu plugin Lua de download preferido (ex.: `spacebunny.lua` ou `download.lua`).

---

<a id="err-503"></a>
### Erro 503: Plugins desativados no config.yaml

**Causa**: o interruptor de plugins na configuração do SLSsteam está explicitamente em `Plugins: no`.

**Resolução**:
1. Abra `~/.config/SLSsteam/config.yaml` em um editor de texto.
2. Encontre a linha `Plugins: no` e mude para:
   ```yaml
   Plugins: yes
   ```
3. Salve o arquivo e reinicie o Steam.

---

<a id="err-504"></a>
### Erro 504: `config.yaml` do SLSsteam não encontrado

**Causa**: `~/.config/SLSsteam/config.yaml` não existe. O SLSsteam precisa ser iniciado pelo menos uma vez para criar a estrutura padrão da configuração.

**Resolução**:
1. Inicie o Steam pelo SLSsteam uma vez.
2. Espere o Steam chegar à tela principal da loja ou da biblioteca.
3. Confirme que `~/.config/SLSsteam/config.yaml` foi gerado.

---

<a id="err-505"></a>
### Erro 505: Ponte Epsilon offline

**Causa**: o script do navegador não consegue conectar a `http://127.0.0.1:1952`. O socket de usuário do systemd não foi iniciado ou o Epsilon não está instalado.

**Resolução**:
1. Veja o status do socket:
   ```bash
   systemctl --user status epsilon.socket
   ```
2. Ative e inicie o socket:
   ```bash
   systemctl --user enable --now epsilon.socket
   ```
3. Teste a conectividade localmente:
   ```bash
   curl -s http://127.0.0.1:1952/ping
   ```
   Se retornar um JSON com `"service": "epsilon"`, atualize a página da loja.

---

<a id="err-701"></a>
### Erro 701: Chaves de descriptografia não encontradas

**Causa**: não foi possível resolver depots ou chaves de descriptografia válidos para este título.

**Resolução**:
1. Confirme se o jogo exige contas de terceiros ou DRM de launcher externo.
2. Verifique se existem pacotes de manifestos para este AppID no Hubcap.

---

<a id="err-707"></a>
### Erro 707: Erro geral de injeção

**Causa**: ocorreu uma exceção inesperada ao processar o pedido de injeção.

**Resolução**:
1. Veja o log ao vivo do serviço do systemd para mais detalhes:
   ```bash
   journalctl --user -u epsilon.service -n 50 --no-pager
   ```
2. Se o problema persistir, teste reiniciar o socket:
   ```bash
   systemctl --user restart epsilon.socket
   ```
