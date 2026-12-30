# Space Marine em pt-BR

Tradução para português do Brasil do **Warhammer 40,000: Space Marine** (2011, Steam appid 55150). Cobre legendas, falas, menus, descrições, dicas e conquistas.

Para instalar com janela, sem terminal: veja [Instalar sem terminal](../README.md#instalar-sem-terminal).

## Como usar

```
spacemarine-ptbr instalar      # instala ou reinstala (rode com o jogo fechado)
spacemarine-ptbr desinstalar   # volta o inglês original
spacemarine-ptbr status        # mostra o que está instalado
```

- Também dá para usar os atalhos de dois cliques que ficam em `atalhos/` (`Space Marine pt-BR - Instalar` e `- Desinstalar`). Eles rodam o mesmo comando com `--janela` e mostram o resultado num aviso; o comando precisa estar no `PATH`.
- O comando procura o jogo nas bibliotecas da Steam; para outra pasta, use `SPACEMARINE_DIR`.
- Para ver as falas, ligue as legendas em **Opções > Áudio**.
- Depois de uma atualização da Steam, ou de usar "Verificar integridade dos arquivos", rode `instalar` de novo.
- Se o multiplayer online reclamar de arquivos alterados, rode `desinstalar` antes de jogar online.
- Os originais ficam guardados em `~/.local/share/spacemarine-ptbr/original/`.
- O comando precisa do Python 3 com Pillow (PIL). O programa com janela não precisa de nenhum dos dois.

## O que o mod altera

| Arquivo do jogo | O que muda |
|---|---|
| `data/locale/english/ucs.pc` | 10.291 dos 10.293 textos; os 2 que faltam são tabelas de glifos de teste. É u32 do tamanho + zlib(UTF-16LE, linhas `id<TAB>texto`). |
| `data/packages/ui_common_pc.oppc` | A fonte do jogo (XBourgeoix, `fonts_en`) ganha Ã ã Õ õ, que ela não tinha. |

### Fonte

O jogo desenha o texto pelo contorno vetorial da fonte (DefineFont3 do Scaleform/GFX). Os slots Ą ą Ę ę, do polonês e inúteis em pt-BR, foram redesenhados como Ã ã Õ õ: a letra base mais o til do próprio Ñ/ñ. No texto, o instalador troca Ã→Ą, ã→ą, Õ→Ę e õ→ę.

Também foram redesenhados o atlas `fonts_en_F0` e o avanço dessas letras. O glifo ≈ (não usado) foi esvaziado para o bloco da fonte manter o tamanho, de modo que nada mais no pacote muda de lugar. O pacote OBPK tem um bloco de assinatura no cabeçalho, mas o jogo não o confere (testado em 09/12/2026).

## Tradução

- `traducao/regras-e-glossario.md` traz as regras e a terminologia. Nomes próprios, unidades e equipamentos do WH40k ficam em inglês (Space Marine, Ork, Bolter, Chainsword, Warp…); patentes e o resto vão para o português.
- `traducao/ingles.tsv` tem o texto original por id e `traducao/lotes/` as 6.735 frases únicas. Os dois ficam fora do repositório, porque o texto original pertence aos donos do jogo: saem do `data/locale/english/ucs.pc` da sua cópia (formato na tabela acima). Ainda não há um script de extração aqui.
- `traducao/saida/` guarda as traduções de cada lote, e `traducao/ptbr.tsv` o resultado final por id, gerado por `ferramentas/juntar.py`.

Para corrigir um texto, edite a linha correspondente em `traducao/saida/lote_*.tsv` e rode (o `validar.py` e o `juntar.py` precisam do texto original no lugar):

```
python3 -I ferramentas/validar.py todos
python3 -I ferramentas/juntar.py
spacemarine-ptbr instalar
```

## Ferramentas

| Arquivo | Função |
|---|---|
| `ferramentas/smfont.py` | Lê e escreve DefineFont3, FontTextureInfo, shapes SWF e tags GFX. |
| `ferramentas/fonte.py` | Gera o pacote com a fonte corrigida a partir do original. |
| `ferramentas/validar.py` | Confere marcadores (`%..%`, `\n`, `<>`, `[]`), caracteres da fonte, MAIÚSCULAS e tamanho dos rótulos. |
| `ferramentas/conferir_glossario.py` | Confere a terminologia. |

## Pontas soltas conhecidas (09/12/2026)

- A tradução completa ainda não foi testada jogando. O jogo só carregou a fonte e 19 textos de menu.
- "sentry guns" aparece como "torretas sentinela" e também como "canhões sentinela".
- Psychic Scourge aparece no masculino e no feminino.
- "Missile Launcher" aparece em inglês e como "Lança-mísseis".
- As descrições das classes do multijogador mantêm "Rifle".
- Mantidos em inglês de propósito: o aviso legal de copyright, as linhas de teste e desenvolvimento, e os nomes de Capítulos e Legiões.
- Pode haver texto embutido nas telas GFX ainda em inglês; quase tudo é texto provisório que o jogo substitui.
