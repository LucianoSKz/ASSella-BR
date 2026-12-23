import { defineConfig } from 'vitepress'

// GitHub Pages project site: https://lucianoskz.github.io/ASSella-BR/
const base = '/ASSella-BR/'

export default defineConfig({
  title: 'ASSella-BR',
  description: 'ASSella traduzido para Português (Brasil) — gerenciador de jogos e DLCs do Steam para SteamOS e Linux.',
  lang: 'pt-BR',
  base,
  cleanUrls: true,
  ignoreDeadLinks: true,
  srcExclude: ['**/DEPENDENCIES.md', '**/OPTIONAL_COMPONENTS.md', '**/THEMES.md'],
  head: [
    ['link', { rel: 'icon', type: 'image/png', href: `${base}logo.png` }]
  ],
  themeConfig: {
    logo: '/logo.png',
    siteTitle: 'ASSella-BR',
    nav: [
      { text: 'Guia de instalação', link: '/install' },
      { text: 'Uran', link: '/uran' },
      { text: 'Epsilon', link: '/epsilon' },
      {
        text: 'Documentação',
        items: [
          { text: 'Interface de linha de comando (CLI)', link: '/cli' },
          { text: 'Multijogador online', link: '/online-multiplayer' },
          { text: 'Temas', link: '/themes' },
          { text: 'Dependências', link: '/dependencies' },
          { text: 'Componentes opcionais', link: '/optional-components' },
          { text: 'Correção de boot loop no Modo Jogo (TTY)', link: '/recovery-tty' }
        ]
      },
      { text: 'Lançamentos', link: 'https://github.com/LucianoSKz/ASSella-BR/releases' }
    ],
    sidebar: [
      {
        text: 'ASSella',
        items: [
          { text: 'Guia de instalação', link: '/install' },
          {
            text: 'Baixar jogos',
            link: '/downloading',
            items: [
              { text: 'Traga seu próprio .lua', link: '/guides/import-lua' }
            ]
          },
          { text: 'Biblioteca', link: '/library' },
          { text: 'Detalhes do jogo', link: '/game-details' },
          {
            text: 'AT0-M',
            link: '/at0m-guide',
            items: [
              { text: 'Plugins', link: '/plugins' }
            ]
          },
          {
            text: 'Guias',
            collapsed: false,
            items: [
              { text: 'Modo somente DLC', link: '/guides/dlc-only' },
              { text: 'Fazer downgrade de um jogo', link: '/guides/downgrade' },
              { text: 'Fixar uma build', link: '/guides/pin-build' },
              { text: 'Desinstalar um jogo', link: '/guides/uninstall' },
              { text: 'Bypass do launcher', link: '/guides/launcher-bypass' }
            ]
          },
          { text: 'Por que o ASSella?', link: '/compare' }
        ]
      },
      {
        text: 'Uran',
        items: [{ text: 'Uran (Plugin do Decky)', link: '/uran' }]
      },
      {
        text: 'Epsilon',
        items: [{ text: 'Epsilon (Ponte do navegador)', link: '/epsilon' }]
      },
      {
        text: 'Documentação',
        collapsed: true,
        items: [
          { text: 'Interface de linha de comando (CLI)', link: '/cli' },
          { text: 'Guia de multijogador online', link: '/online-multiplayer' },
          { text: 'Guia de temas', link: '/themes' },
          { text: 'Dependências', link: '/dependencies' },
          { text: 'Componentes opcionais', link: '/optional-components' },
          { text: 'Correção de boot loop no Modo Jogo (TTY)', link: '/recovery-tty' }
        ]
      }
    ],
    socialLinks: [
      { icon: 'github', link: 'https://github.com/LucianoSKz/ASSella-BR' }
    ],
    search: {
      provider: 'local',
      options: {
        translations: {
          button: {
            buttonText: 'Pesquisar',
            buttonAriaLabel: 'Pesquisar'
          },
          modal: {
            displayDetails: 'Exibir lista detalhada',
            resetButtonTitle: 'Limpar pesquisa',
            backButtonTitle: 'Fechar pesquisa',
            noResultsText: 'Nenhum resultado para',
            footer: {
              selectText: 'para selecionar',
              selectKeyAriaLabel: 'enter',
              navigateText: 'para navegar',
              navigateUpKeyAriaLabel: 'seta para cima',
              navigateDownKeyAriaLabel: 'seta para baixo',
              closeText: 'para fechar',
              closeKeyAriaLabel: 'esc'
            }
          }
        }
      }
    },
    outlineTitle: 'Nesta página',
    returnToTopLabel: 'Voltar ao topo',
    sidebarMenuLabel: 'Menu',
    darkModeSwitchLabel: 'Aparência',
    lightModeSwitchTitle: 'Mudar para o tema claro',
    darkModeSwitchTitle: 'Mudar para o tema escuro',
    langMenuLabel: 'Alterar idioma',
    skipToContentLabel: 'Pular para o conteúdo',
    docFooter: {
      prev: 'Página anterior',
      next: 'Próxima página'
    },
    notFound: {
      title: 'PÁGINA NÃO ENCONTRADA',
      quote: 'Mas se você não mudar de direção e continuar procurando, pode acabar chegando onde está indo.',
      linkText: 'Voltar para a página inicial',
      linkLabel: 'ir para a página inicial'
    },
    footer: {
      message: 'O Assella é um projeto pessoal feito por paixão, construído em cima do projeto Lain. Foi desenvolvido ao longo de vários meses por um enxame de agentes de IA e testado por um pequeno grupo de voluntários humanos.',
      copyright: 'Agentes de IA envolvidos: Google Gemini (Hydrogen, Neon, 3.8, 3.5, 2.5) · Anthropic Claude (Sonnet 5.5, 4.6) · DeepSeek 4.1 · Kimi 2.5 · MiniMax M3.1 · GLM 5.3 · Codex GPT (6.2 Astra, 6.1 Sol, 6 Luna)'
    }
  }
})
