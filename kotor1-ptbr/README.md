# Star Wars: Knights of the Old Republic (KOTOR 1): tradução pt-BR

Tradução das legendas, menus e descrições do jogo para português do Brasil. As vozes continuam em inglês.

Para instalar com janela, sem terminal: veja [Instalar sem terminal](../README.md#instalar-sem-terminal).

## Estado

Traduzido e instalado (15/12/2026): os 50 lotes, 38.740 frases únicas, 48.514 textos no `dialog.tlk`.
Conferido por script contra o original: nenhum código `<...>` nem quebra de linha diferente, nenhum metadado de som alterado, ida e volta do TLK idêntica.
Falta testar jogando (legendas de uma conversa de verdade, o enigma do droide assassino, telas de menu e de ficha).
Lista de coisas para conferir em jogo: `traducao/pendencias.md`.

## O que muda no jogo

Só o `dialog.tlk` (na pasta do jogo). Ele guarda todo o texto: 48.560 entradas, 38.740 frases únicas, cerca de 626 mil palavras.
Voz, vídeo, texturas e `chitin.key` não mudam.
O `kotor1-ptbr jogar` mexe em mais duas coisas, só por causa da tela: 21 bytes do `swkotor.exe` e um arquivo de HUD
em `Override/` (ver "Tela cheia e resolução").
As fontes do jogo já trazem o Latin-1 completo (ã õ ç é á í ó ú â ê ô à), então não precisa redesenhar fonte.

## Como usar

```
kotor1-ptbr instalar      instala (ou reinstala) a tradução
kotor1-ptbr desinstalar   volta o dialog.tlk original em inglês
kotor1-ptbr status        mostra o que está instalado
kotor1-ptbr jogar [altura]   abre o jogo em tela cheia no monitor escolhido (ver "Tela cheia e resolução")
kotor1-ptbr resolucao aplicar|reverter|status   patch de resolução do swkotor.exe
```

Os atalhos de clique (`atalhos/*.desktop`) chamam `kotor1-ptbr` pelo nome, que precisa estar no `PATH`; crie o link com
`ln -s "$PWD/kotor1-ptbr" ~/.local/bin/kotor1-ptbr`.

Feche o jogo antes. O original fica guardado em `~/.local/share/kotor1-ptbr/original/dialog.tlk`
(os arquivos do jogo não entram neste repositório, e o texto original em inglês também não: `traducao/ingles.tsv` e
`traducao/lotes/` saem da sua cópia do jogo com `ferramentas/extrair.py`).
O comando usa a cópia já traduzida ou a do Heroic (`~/Games/Heroic/Star Wars Knights of the Old Republic`), depois a da Steam, e diz qual pasta usou (`jogar` e `resolucao` usam a do Heroic primeiro); para outra, use `KOTOR1_DIR`.

## Tela cheia e resolução

O jogo é de 2003: só aceita 800x600, 1024x768, 1280x960 e 1600x1200, e no Linux abre sempre no monitor principal.
`kotor1-ptbr jogar` resolve as duas coisas e é o jeito de abrir o jogo (o botão Jogar do Heroic não passa por aqui).
Ele foi feito para a minha instalação: jogo da Amazon pelo Heroic (Flatpak), Proton-CachyOS, umu e um script meu,
o `gs4k`, que só monta a linha do gamescope (`gamescope -w L -h A -W tela_L -H tela_A -r taxa -f ... -- comando`).
Em outra instalação, os caminhos ficam no começo do `kotor1-ptbr`. O patch confere os bytes antes de gravar e só
entra no `swkotor.exe` desta versão (Amazon).
O que ele faz:

- aplica o patch de 21 bytes no `swkotor.exe` (`ferramentas/resolucao.py`): três pontos tiram as listas fixas de
  resolução e um acerta o mouse do menu principal. O original fica em
  `~/.local/share/kotor1-ptbr/original/swkotor.exe`. "Verificar e reparar" no Heroic desfaz o patch; o `jogar`
  reaplica sozinho;
- grava no `swkotor.ini` a resolução interna, `FullScreen=1` e `V-Sync=1` (sem V-Sync o jogo passa de 500 FPS);
- grava em `Override/` o HUD da partida reposicionado para essa resolução (`ferramentas/hud.py`), feito a partir do
  HUD de 1600x1200 do próprio jogo;
- abre o jogo dentro do gamescope (pelo `gs4k`) em tela cheia no monitor `KOTOR1_TELA` (padrão `DP-3`; se não existir, o primeiro da lista do `xrandr`), com
  o Proton e o prefixo do Heroic.

`kotor1-ptbr jogar` roda na resolução do monitor (1080 linhas); `kotor1-ptbr jogar 1440` usa 2560x1440 reduzido
para a tela (imagem mais nítida). Menus, HUD e textos têm tamanho fixo em pixels: quanto maior a resolução interna,
menores ficam (as telas de menu ocupam 1/3 da largura em 1080 e 1/4 em 1440).

Para desfazer tudo: `kotor1-ptbr resolucao reverter` e apagar `Override/mipc2*.gui` na pasta do jogo.

O que foi descoberto no caminho (15/12/2026), para não repetir:

- O ini que vale é o do prefixo (`.../AppData/Roaming/LucasArts/kotor/swkotor.ini`), não o da pasta do jogo; o
  jogo o regrava ao sair.
- Sem gamescope, a janela do jogo e a resolução interna divergem nos três modos testados (tela cheia do Wine,
  janela + regra do KWin, área de trabalho virtual do Wine): imagem cortada, metade preta ou 800x600 no canto.
- Dentro do gamescope o jogo funciona, mas a janela do gamescope tem que nascer no monitor certo: movê-la depois
  de aberta (o que o `GS4K_OUTPUT` do `gs4k` faz) deixa este jogo preto ou derruba o gamescope. Por isso o `jogar`
  usa o backend SDL em modo X11 (`SDL_VIDEODRIVER=x11 --backend sdl --display-index N`), o único que escolhe o
  monitor ao criar a janela.
- Para ver o que o jogo desenha sem capturar a tela: `GAMESCOPE_WAYLAND_DISPLAY=gamescope-0 gamescopectl screenshot arquivo.png`.
- O HUD da partida tem cada botão numa posição fixa e o jogo escolhe o arquivo só pela largura: 1024 `mipc210x7`,
  1280 `mipc212x9`, 1600 e 1920 `mipc216x12`, qualquer outra `mipc28x6` (o de 800x600). Em 1920x1080 ele usa o de
  1600x1200 sem ajustar, então os retratos do grupo e a barra de ações ficam abaixo da tela. Por isso o `jogar`
  grava o HUD refeito com o nome que o jogo procura naquela largura.
- Menu principal: em largura fora da lista (800, 1024, 1280, 1600, 1920) o jogo desenha a caixa centrada como
  800x600 e testa o mouse como 640x480; o item só acende com o ponteiro 80 px à direita e 60 px abaixo. O quarto
  ponto do patch faz essas larguras usarem o menu de 1600x1200, que não tem o defeito. As outras telas de menu
  (640x480 centradas) nunca tiveram.
- Dá para testar o jogo sem ocupar monitor: `gamescope --backend headless`, `xdotool` no `DISPLAY` do gamescope
  para mouse e teclado, e o `gamescopectl screenshot` acima. Foi assim que 1920x1080 e 2560x1440 foram conferidos
  (menu principal, criação de personagem, salvar e carregar, HUD e clique nos botões do HUD).

## Pastas

```
kotor1-ptbr           o comando
ferramentas/          tlk.py (ler/gravar TLK), extrair.py, validar.py, juntar.py, resolucao.py (patch do exe),
                      hud.py (HUD para qualquer resolução), jogar.py (contas do `jogar`), teste_*.py (autotestes)
traducao/ingles.tsv   id do jogo -> texto em inglês (gerado por extrair.py; fica fora do repositório)
traducao/lotes/       frases únicas em inglês, uNNNNN<TAB>texto, 50 lotes (idem)
traducao/saida/       tradução de cada lote (mesmas chaves, mesma ordem)
traducao/ptbr.tsv     id do jogo -> texto em português (gerado por juntar.py)
traducao/regras-e-glossario.md   regras para quem traduz
atalhos/              atalhos de clique (jogar, jogar em 2K, instalar, desinstalar)
```

## Fluxo

1. `python3 -I ferramentas/extrair.py` refaz `ingles.tsv` e os lotes a partir do `dialog.tlk` original.
2. Cada lote é traduzido para `traducao/saida/lote_NN.tsv` seguindo `regras-e-glossario.md`.
3. `python3 -I -B ferramentas/validar.py NN` (ou `todos`) confere códigos, quebras de linha e caracteres. Tokens de gênero `<a/b>` (ex.: `<sir/madam>`) dão erro: o jogo troca pelo gênero do jogador, então a frase é reescrita em forma neutra.
4. `python3 -I ferramentas/juntar.py` gera `traducao/ptbr.tsv`; depois `kotor1-ptbr instalar`.

## Decisões

- Só o `dialog.tlk` é trocado; o formato (TLK V3.0, texto em cp1252) é regravado byte a byte, só com o texto novo.
- Frases repetidas são traduzidas uma vez (a chave `uNNNNN` é a frase única).
- Nomes próprios e termos do universo ficam em inglês quando o jogo no Brasil não tem tradução oficial (ver glossário).
- KOTOR 2 (The Sith Lords) vem depois, em `kotor2-ptbr/`, com o mesmo molde.
