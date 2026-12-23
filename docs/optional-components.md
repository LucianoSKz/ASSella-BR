# Componentes opcionais

Goldberg, Steamless e SLScheevo **não** vêm embutidos no ASSella. Eles são
baixados sob demanda do Cloudflare R2 na primeira vez que forem necessários.

Só o Goldberg ocupava 81 MB dos 98 MB em `src/deps/` — 34,8 MB comprimido — e
apenas uma minoria dos jogos precisa dele (os que têm build do Steam que emula
multijogador). Mantê-lo fora significa que uma nova versão do Goldberg pode sair sem
recompilar o AppImage.

## Para usuários

Abra **Configurações → Ferramentas → Componentes opcionais**. Cada componente tem um botão:

- **Baixar** — não instalado
- **Atualizar** — instalado, mas há uma versão mais nova disponível
- desativado — instalado e atualizado

Nada é baixado até você pedir, e nenhuma ação falha por falta de um
componente: ao clicar em *Aplicar Goldberg* em um jogo, ou ao ativar
*Aplicar Goldberg automaticamente* durante um download, o ASSella simplesmente
oferece o botão de download no lugar.

As instalações são verificadas com um SHA-256 de `components_manifest.json`. Um
download corrompido ou interrompido nunca substitui uma instalação que funciona.

## Arquitetura
O aplicativo baixa componentes opcionais sob demanda do Cloudflare R2, verificando a integridade via hashes SHA-256 contra `components_manifest.json`.
