# Projeto de Traduções

Traduções de jogos para português do Brasil, para jogar no Linux. Cada jogo tem a sua pasta, com a tradução, as ferramentas, um comando de instalar e desinstalar e os atalhos de dois cliques (em `atalhos/`).

| Jogo | Pasta | Comando | Estado |
|---|---|---|---|
| Warhammer 40,000: Space Marine (2011) | [`spacemarine-ptbr/`](spacemarine-ptbr/README.md) | `spacemarine-ptbr instalar\|desinstalar\|status` | pronto |
| Star Wars: Knights of the Old Republic (2003) | [`kotor1-ptbr/`](kotor1-ptbr/README.md) | `kotor1-ptbr instalar\|desinstalar\|status\|jogar` | traduzido; em teste jogando |

O que é traduzido é o texto: legendas, menus e descrições. As vozes continuam no idioma original.

## Como usar

Você precisa do jogo original instalado e de Python 3 (o do Space Marine também usa Pillow).

```
git clone https://github.com/mathewsfs/projeto-de-traducoes.git
cd projeto-de-traducoes
for g in spacemarine-ptbr kotor1-ptbr; do ln -s "$PWD/$g/$g" ~/.local/bin/$g; done
kotor1-ptbr instalar
```

- Feche o jogo antes de instalar ou desinstalar.
- O instalador guarda os arquivos originais em `~/.local/share/<projeto>/original/` e o `desinstalar` os devolve.
- Cada comando procura o jogo numa pasta padrão; para outra, use `SPACEMARINE_DIR` ou `KOTOR1_DIR` (detalhes no README de cada jogo).
- Os atalhos `.desktop` chamam o comando pelo nome, então ele precisa estar no `PATH`. Eles mostram o resultado numa janela (`kdialog`). Se o KDE perguntar se o arquivo é confiável na primeira vez, responda que sim.

## Aviso

- Projeto de fã, sem vínculo com os donos dos jogos. Os nomes e as marcas pertencem a eles.
- Nenhum arquivo dos jogos está aqui, e o texto original em inglês também não: o instalador monta a tradução em cima da sua cópia do jogo.
- As traduções foram feitas com apoio de IA (Claude) e conferidas por script: códigos do jogo, quebras de linha e caracteres que a fonte desenha. Pode haver erro de sentido ou de contexto; se achar um, abra uma issue.

## Novo jogo

Crie uma pasta `<jogo>-ptbr/` seguindo o modelo das que já existem:

- `traducao/` com as saídas de cada lote, o resultado final, as regras e o glossário. O texto original (`ingles.tsv`, `lotes/`) fica só na sua máquina: o `.gitignore` já deixa os dois de fora.
- `ferramentas/` com as ferramentas de extração, validação e montagem.
- Um comando com `instalar`, `desinstalar` e `status`.
- `atalhos/` com os atalhos de clique.
- Um `README.md`.

Depois acrescente a linha na tabela acima.
