# Guia de temas personalizados do ASSella

O ASSella 3.0 suporta temas personalizados definidos pelo usuário, carregados diretamente do seu diretório de configuração pessoal. Você pode personalizar a cor de destaque, a cor de fundo, o papel de parede de fundo e os ícones de indicador de caixa de seleção/tabela do tema.

---

## 1. Onde colocar os arquivos do tema

Todos os temas personalizados e os assets associados ficam em:

```text
~/.local/share/ACCELA/themes/
```

> **Nota:** Se este diretório ainda não existir, o ASSella o cria automaticamente na primeira inicialização, com um arquivo `example_theme.json.template` de exemplo. Você também pode criá-lo manualmente com:
> ```bash
> mkdir -p ~/.local/share/ACCELA/themes
> ```

---

## 2. Estrutura do JSON do tema

Cada tema é um arquivo `.json` separado dentro da pasta `themes/` (ex.: `~/.local/share/ACCELA/themes/cyberpunk.json`).

### Propriedades principais

| Propriedade | Tipo | Obrigatória? | Descrição |
| :--- | :--- | :--- | :--- |
| `id` | `string` | Recomendada | Identificador interno único (alfanumérico minúsculo, ex.: `"cyberpunk"`). |
| `name` | `string` | **Sim** | Nome exibido no menu suspenso de temas do ASSella, em Configurações. |
| `accent_color` | `string` | **Sim** | Cor hexadecimal (`#RRGGBB`) usada em botões, abas ativas, destaques e bordas. |
| `background_color`| `string` | **Sim** | Cor hexadecimal (`#RRGGBB`) usada como fundo base da janela e dos painéis. |
| `background_image`| `string` | *Opcional* | Nome do arquivo de imagem (PNG/JPG) relativo a `themes/` ou um caminho absoluto. |
| `checkbox_unlit` | `string` | *Opcional* | Ícone (PNG/SVG) exibido nas caixas de seleção e itens de tabela **desmarcados**. |
| `checkbox_lit` | `string` | *Opcional* | Ícone (PNG/SVG) exibido nas caixas de seleção e itens de tabela **marcados**. |

---

## 3. Exemplos

### A. Tema mínimo (`minimal_purple.json`)

```json
{
    "id": "minimal_purple",
    "name": "Minimal Lavender",
    "accent_color": "#b39ddb",
    "background_color": "#121016"
}
```

### B. Tema completo com papel de parede e indicadores personalizados (`halloween_custom.json`)

```json
{
    "id": "halloween_custom",
    "name": "Spooky Hollow (Custom)",
    "accent_color": "#ff7518",
    "background_color": "#141211",
    "background_image": "hollow_bg.jpg",
    "checkbox_unlit": "pumpkin_dark.png",
    "checkbox_lit": "pumpkin_lit.png"
}
```

Estrutura de diretório deste tema:
```text
~/.local/share/ACCELA/themes/
├── halloween_custom.json
├── hollow_bg.jpg
├── pumpkin_dark.png
└── pumpkin_lit.png
```

---

## 4. Como o Material You e os utilitários de cor pastel funcionam

Você não precisa especificar cada tom de cada elemento da interface. O **motor de cores Material You** embutido no ASSella calcula automaticamente:
- **Tons de superfície e contêiner:** gera tintas suaves de superfície derivadas do seu `accent_color` e `background_color`.
- **Fundo de linhas selecionadas:** tons profundos e suaves de contêiner para o texto continuar nítido e legível.
- **Estados de foco e hover:** valores dinâmicos de translucidez baseados na decomposição RGB.
- **Selos semânticos:** indicadores pastel harmonizados para mensagens de status (ex.: verde sálvia pastel para `Verificar arquivos` / `Validado`, âmbar quente para `Atualização disponível`).

---

## 5. Diretrizes para caixas de seleção e indicadores temáticos

Ao fornecer `checkbox_unlit` e `checkbox_lit`:
- **Tamanho recomendado:** 16×16 a 32×32 pixels (PNG com canal alfa ou SVG).
- **Dica de design:** silhuetas com alto contraste funcionam melhor (ex.: um contorno ou silhueta para `unlit`, e um gráfico brilhante e iluminado para `lit`).
- Se omitidos, o ASSella usa automaticamente indicadores geométricos arredondados elegantes, estilizados com a cor `accent_color` do seu tema.

---

## 6. Como aplicar seu tema no ASSella

1. Coloque seu arquivo `.json` e quaisquer imagens que o acompanham em `~/.local/share/ACCELA/themes/`.
2. Abra o **ASSella**.
3. Vá em **Configurações** (`Ctrl+S` ou o ícone de engrenagem) → aba **Estilo**.
4. No menu suspenso **Predefinição de tema**, seu novo tema aparece com o nome personalizado.
5. Selecione-o — sua paleta de cores, papel de parede e indicadores são aplicados na hora!
