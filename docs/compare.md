---
title: ASSella vs ACCELA
outline: false
---

# ASSella vs ACCELA

<script setup>
const Y = 'yes', N = 'no', P = 'part'
const groups = [
  { title: 'Download', rows: [
    ['Baixar jogos com o DepotDownloader', Y, Y],
    ['Downloads nativos do Steam (AT0-M)', N, Y, 'O próprio Steam baixa e atualiza o jogo'],
    ['Atualizações delta', N, Y, 'As atualizações baixam só as partes alteradas, não o jogo inteiro'],
    ['Ajuste automático de velocidade', N, Y, 'Descobre o número ideal de downloads paralelos para sua conexão'],
    ['Predefinições inteligentes de depots e edições', P, Y, 'Plataforma, idioma e edição escolhidos para você'],
    ['Modo somente DLC', P, Y, 'Tem o jogo base? Adicione só as DLCs'],
    ['Traga seu próprio .lua / .manifest', P, Y, 'Arraste e solte, ou Biblioteca → Procurar LUA'],
    ['Branches e builds', P, Y],
    ['Lista de builds testadas (Vozes)', N, Y, 'Recomenda builds confiáveis para jogos problemáticos'],
    ['Rollback para qualquer build do SteamDB', N, Y],
    ['Fixar uma build', N, Y],
    ['Funciona quando sua operadora bloqueia o Hubcap', N, Y, 'Alternativa com Cloudflare worker'],
    ['Progresso de download animado', P, Y],
  ]},
  { title: 'Atualizações', rows: [
    ['Verificação de atualizações', P, Y, 'SteamCMD e Steam PICS verificados em paralelo'],
    ['Atualizar tudo com um clique', N, Y],
    ['Atualizações sem Hubcap (provedores de MRC)', N, Y, 'Somente AT0-M; provedores podem cair, então não é sempre confiável'],
  ]},
  { title: 'Integração com o Steam', rows: [
    ['Sem reiniciar o Steam após instalar (API do SLSsteam)', P, Y, 'Jogos aparecem e somem na hora'],
    ['Desinstalação instantânea', N, Y],
    ['Tickets de propriedade do SLSsteam', N, Y, 'Importe, verifique e remova por jogo'],
    ['Verificação de saúde e correção de configuração em um clique', N, Y],
    ['Corretor de configuração do SLSsteam (ASShead)', N, Y, 'Reconstrói o config.yaml no modelo mais recente, mantendo todas as suas entradas'],
    ['Chaves ausentes buscadas de novo automaticamente', N, Y, 'Chaves que faltavam são buscadas de novo quando o Hubcap as recebe'],
  ]},
  { title: 'Biblioteca e página do jogo', rows: [
    ['Biblioteca com desinstalação', Y, Y],
    ['Seleção múltipla: atualizar, desinstalar ou mover vários jogos', N, Y],
    ['Página de detalhes do jogo com abas', N, Y, 'Info, Depots, Builds, Ferramentas, Tickets'],
    ['Selos do ProtonDB e do SteamDB', N, Y],
    ['Histórico de builds do SteamDB', N, Y, 'Direto; Byparr só como alternativa opcional'],
    ['Desinstalação avançada (prefixo, saves na nuvem)', Y, Y],
    ['Limpeza "Eu comprei o jogo"', N, Y],
    ['Mods do Workshop', N, Y, 'Pelo AT0-M (o downloader antigo foi descontinuado)'],
  ]},
  { title: 'Correções e online', rows: [
    ['SLSonline (Fake AppID 480)', Y, Y],
    ['Netsock e proxy EOS', N, Y],
    ['Bypass do launcher', N, Y],
    ['Steamless e Goldberg', Y, Y, 'No ASSella, baixados só quando você precisa'],
    ['Conquistas (SLScheevo)', Y, Y],
  ]},
  { title: 'Ecossistema', rows: [
    ['Plugin do Decky para o Modo Jogo (Uran)', N, Y],
    ['Botão no navegador na Steam e no SteamDB (Epsilon)', N, Y],
    ['Plugins do SLSsteam assinados e com atualização automática', N, Y],
    ['Interface web / modo headless', N, Y],
  ]},
  { title: 'Desktop e sistema', rows: [
    ['Interface moderna e com temas', P, Y],
    ['App menor; extras baixados sob demanda', N, Y],
    ['Modo linha de comando', Y, Y],
    ['Atalhos na área de trabalho com ícones do SteamGridDB', Y, Y],
    ['Links accela:// e menu de contexto de .zip (Windows)', Y, N],
    ['Sons e GIFs personalizados', Y, P],
  ]},
]
const highlights = [
  { t: 'Sem reiniciar o Steam, nunca', d: 'O ASSella fala com o Steam ao vivo pela API do SLSsteam. Jogos que você instala aparecem no Steam na hora, desinstalações somem na hora e mudanças de configuração valem com o Steam aberto.', wide: true },
  { t: 'É o Steam que baixa', d: 'Com o AT0-M é o cliente do Steam que baixa e atualiza seus jogos, como se fossem jogos que você possui.', link: '/at0m-guide' },
  { t: 'Só o que mudou', d: 'As atualizações baixam só as partes alteradas (atualizações delta), e a velocidade do download se ajusta sozinha.' },
  { t: 'Atualizações mais inteligentes', d: 'SteamCMD e Steam PICS são verificados lado a lado, e todos os seus jogos atualizam com um clique.' },
  { t: 'Qualquer versão que você quiser', d: 'Volte para qualquer build do SteamDB, fixe-a, ou comece a partir dos seus próprios arquivos .lua e manifest.', link: '/guides/downgrade' },
  { t: 'Modo Jogo e navegador', d: 'O Uran adiciona jogos pelo Modo Jogo, e o Epsilon pela Steam Store e pelo SteamDB no navegador.', link: '/uran' },
  { t: 'Se verifica sozinho', d: 'A aba Saúde encontra configurações quebradas do SLSsteam e corrige com um clique. Ferramentas raramente usadas só são baixadas quando você precisa.' },
]
const icon = v => v === 'yes' ? '✓' : v === 'no' ? '—' : 'Em parte'
</script>

<div class="vs-hero">
  <div class="vs-side">
    <img src="/images/compare/accela.png" alt="ACCELA" />
    <div class="vs-name">ACCELA</div>
    <div class="vs-sub">O original</div>
  </div>
  <div class="vs-mid">VS</div>
  <div class="vs-side vs-new">
    <img src="/logo.png" alt="ASSella" />
    <div class="vs-name">ASSella</div>
    <div class="vs-sub">Construído em cima dele</div>
  </div>
</div>

<p class="vs-intro">O ASSella é construído em cima do <b>ACCELA</b> e mantém tudo o que fez ele ser bom. Veja o que cada um faz, lado a lado.</p>

<div class="vs-hl">
  <component :is="h.link ? 'a' : 'div'" v-for="h in highlights" :key="h.t" :class="['vs-card', { 'vs-wide': h.wide }]" :href="h.link">
    <div class="vs-ct">{{ h.t }}</div>
    <div class="vs-cd">{{ h.d }}</div>
  </component>
</div>

<h2 class="vs-h2">Recurso por recurso</h2>

<div class="vs-legend"><span><b class="yes">✓</b> Sim</span><span><b class="part pill">Em parte</b> Parcialmente</span><span><b class="no">—</b> Não</span></div>

<div v-for="g in groups" :key="g.title" class="vs-group">
  <div class="vs-head"><span>{{ g.title }}</span><span>ACCELA</span><span>ASSella</span></div>
  <div v-for="r in g.rows" :key="r[0]" class="vs-row">
    <div class="vs-feat">{{ r[0] }}<small v-if="r[3]">{{ r[3] }}</small></div>
    <div :class="['vs-cell', r[1]]">{{ icon(r[1]) }}</div>
    <div :class="['vs-cell', r[2]]">{{ icon(r[2]) }}</div>
  </div>
</div>

<style scoped>
.vs-hl { display:grid; grid-template-columns:repeat(3,1fr); gap:12px; margin:22px 0 8px; }
.vs-card { display:block; padding:16px; border-radius:14px; background:var(--vp-c-bg-soft); border:1px solid var(--vp-c-divider);
  text-decoration:none !important; color:inherit !important; transition:border-color .2s, transform .2s; }
a.vs-card:hover { border-color:var(--vp-c-brand-1); transform:translateY(-2px); }
.vs-wide { grid-column:1 / -1; border-color:var(--vp-c-brand-1); background:linear-gradient(135deg, var(--vp-c-brand-soft), var(--vp-c-bg-soft) 60%); }
.vs-wide .vs-ct { font-size:1.15rem; }
.vs-ic { font-size:1.5rem; line-height:1; margin-bottom:8px; }
.vs-ct { font-weight:700; margin-bottom:4px; }
.vs-cd { font-size:.85rem; line-height:1.45; color:var(--vp-c-text-2); }
.vs-h2 { text-align:center; border-top:none !important; margin-top:28px !important; }
@media (max-width: 760px) { .vs-hl { grid-template-columns:1fr 1fr; } }
@media (max-width: 480px) { .vs-hl { grid-template-columns:1fr; } }
.vs-hero { display:flex; align-items:center; justify-content:center; gap:28px; margin:12px 0 8px; }
.vs-side { flex:1; max-width:220px; text-align:center; padding:20px 12px; border-radius:16px;
  background:var(--vp-c-bg-soft); border:1px solid var(--vp-c-divider); }
.vs-new { border-color:var(--vp-c-brand-1); box-shadow:0 0 0 1px var(--vp-c-brand-1) inset; }
.vs-side img { height:84px; width:auto; margin:0 auto 10px; }
.vs-name { font-size:1.35rem; font-weight:700; }
.vs-sub { font-size:.85rem; color:var(--vp-c-text-2); }
.vs-mid { font-weight:800; font-size:1.1rem; color:var(--vp-c-text-3); letter-spacing:.1em; }
.vs-intro { text-align:center; color:var(--vp-c-text-2); }
.vs-legend { display:flex; gap:18px; justify-content:center; font-size:.85rem; color:var(--vp-c-text-2); margin:6px 0 18px; }
.vs-group { border:1px solid var(--vp-c-divider); border-radius:12px; overflow:hidden; margin:16px 0; }
.vs-head, .vs-row { display:grid; grid-template-columns: 1fr 92px 92px; align-items:center; }
.vs-head { background:var(--vp-c-bg-soft); font-weight:700; font-size:.8rem; text-transform:uppercase; letter-spacing:.06em; padding:10px 14px; }
.vs-head span:not(:first-child) { text-align:center; }
.vs-row { padding:9px 14px; border-top:1px solid var(--vp-c-divider); }
.vs-feat { font-size:.95rem; }
.vs-feat small { display:block; color:var(--vp-c-text-3); font-size:.78rem; }
.vs-cell { text-align:center; font-weight:700; font-size:1.05rem; }
.yes { color:#3dd68c; } .no { color:var(--vp-c-text-3); }
.part, .vs-cell.part { color:#f0b429; font-size:.72rem; font-weight:700; }
.vs-cell.part, .pill { justify-self:center; padding:2px 8px; border-radius:999px; background:rgba(240,180,41,.12); }
@media (max-width: 560px) {
  .vs-hero { gap:10px; } .vs-side img { height:56px; }
  .vs-head, .vs-row { grid-template-columns: 1fr 64px 64px; }
}
</style>

## Migrando do ACCELA

A migração é tranquila, porque o ASSella lê os mesmos lugares que o ACCELA usava:

- **Configurações** (chaves de API, cores, pasta de download): o ASSella usa o arquivo de configurações do ACCELA, então tudo vem junto.
- **Jogos baixados:** as mesmas bibliotecas do Steam e a mesma pasta de dados `~/.local/share/ACCELA`, então sua biblioteca aparece na hora.
- **Manifestos e chaves:** os pacotes de manifestos em cache do ACCELA são movidos de `morrenus_manifests/` para `hubcap_manifests/` na primeira inicialização. Seu `config.yaml` do SLSsteam (depots e chaves de descriptografia) fica como está.

**Para trocar:**

1. Feche o ACCELA.
2. Instale o ASSella ([Guia de instalação](/install)).
3. Abra-o. Seus jogos e configurações já estão lá.
4. Opcional: ative o [AT0-M](/at0m-guide) para que o Steam baixe e atualize os jogos para você.

::: tip O que o ASSella ainda não tem
Os links `accela://` e o menu de contexto de `.zip` no Windows do ACCELA, além dos efeitos sonoros, ainda não estão no ASSella. Se você depende de um deles, mantenha o ACCELA por perto. Os dois apps podem ficar instalados lado a lado.
:::
