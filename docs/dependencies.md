# Dependências

## Travadas

O `requirements.txt` é **gerado**. Não edite à mão.

```bash
uv pip compile requirements.in -o requirements.txt --python-version 3.13
```

O `requirements.in` guarda as dependências de topo mantidas à mão; o
arquivo compilado traz as versões exatas de cada dependência transitiva.

## Dependências git fixadas em commits

`steam` e `vdf` vêm do git, e ambos apontavam originalmente para uma **referência
móvel** (`@master` e a tag `v4.0`). Isso significa que uma build podia mudar
sem nenhuma alteração no seu código — "ontem funcionava, hoje quebrou".

Agora eles estão fixados:

```
steam @ git+https://github.com/solsticegamestudios/steam.git@1373e885f26bb636225443787f54d4082283e5f3
vdf   @ git+https://github.com/solsticegamestudios/vdf.git@fb88ea7e38a85476743f5601b0c80d5715034623
```

Para atualizá-los:

```bash
git ls-remote https://github.com/solsticegamestudios/steam.git HEAD
# edit requirements.in with the new SHA, then:
uv pip compile requirements.in -o requirements.txt --python-version 3.13
```

Nota: o `steam` declara o `vdf` internamente via `git+...@v4.0`. O uv rejeita o
mesmo pacote vindo de duas URLs diferentes, então o `vdf` é declarado com a ref do
upstream e o uv o resolve para um commit durante o travamento — que é o que de fato fixa
a build.

## O Python alvo é o 3.13

O AppImage traz **Python 3.13** embutido, e a CI usa 3.13. Compile sempre com
`--python-version 3.13`.

Isso importa mais do que parece: **o Python 3.14 avalia anotações de forma preguiçosa**
(PEP 649). Um import de tipagem faltando, como `Optional` na assinatura de uma função,
importa sem erro no 3.14 e quebra na hora no 3.13. Desenvolver no 3.14
esconde bugs que quebram a build distribuída.

Use `scripts/smoke_import_check.py` depois de qualquer alteração — ele importa cada módulo
*e* resolve as anotações à força, imitando o comportamento imediato do 3.13.

```bash
python3 scripts/smoke_import_check.py     # must exit 0 before building
```

## Removidas por não serem usadas

Verificado zero imports fora dos scripts de exemplo embutidos em `src/deps/`:

| Pacote | Por que foi removido |
|---|---|
| `numpy` | Nunca importado em lugar nenhum do projeto |
| `configobj` | Não usado em `src/` (zero imports) |
| `pycryptodome` | Fork redundante do `pycryptodomex` (`Cryptodome`), que é instalado via `steam` |
| `just-playback`, `tinytag`, `Pillow` | Só referenciados por scripts de exemplo embutidos em `src/deps/` |

Se depois você adicionar código que precise de um deles, adicione de volta ao
`requirements.in` e recompile — não edite o `requirements.txt`.

### `rich` substitui `urwid` no modo CLI

O `rich` faz a interface de terminal no modo CLI (`ui/text_menus.py` e `managers/cli_manager.py`).
O `managers/cli_manager.py` importa `ui/text_menus.py` no nível do módulo, então `rich` é uma
dependência de execução declarada. O `urwid` era usado antes, mas foi substituído pelo `rich` para
dar menus de terminal limpos e acessíveis, tabelas e barras de progresso sem sequestrar a tela com curses.


## A barreira de importação (smoke import)

O `scripts/smoke_import_check.py` importa cada módulo de `src/` e resolve
cada anotação. É a barreira que pega as duas classes de erro acima:

- um import de tipagem faltando que só quebra no 3.13 (as anotações preguiçosas
  do 3.14 escondem isso), e
- uma dependência declarada que não está no ambiente.

Uma dependência faltando é reportada como **falha**, não como pulo. Antes ela era
pulada em silêncio, que é exatamente o que deixou passar o `urwid` ausente:

```
managers.cli_manager
    missing dependency 'urwid' - it is declared in requirements.txt;
    the build would ship broken.
```

Módulos que realmente não podem ser importados sem interface gráfica precisam ser listados
explicitamente em `EXPECTED_SKIPS` com o motivo — "a dependência dele por acaso está faltando"
não é um motivo aceitável.

Rode depois de cada alteração, no ambiente travado:

```bash
QT_QPA_PLATFORM=offscreen /path/to/venv313/bin/python scripts/smoke_import_check.py
```

## Componentes opcionais de execução

Binários grandes (Goldberg, Steamless, SLScheevo) **não** são dependências
do Python e não estão neste arquivo. Eles são baixados sob demanda do R2. Veja o
[Guia de componentes opcionais](/optional-components).
