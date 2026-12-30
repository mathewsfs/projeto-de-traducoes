# Projeto de Traduções

Traduções de jogos para português do Brasil. Há um programa com janela, feito para Linux e Windows, e comandos de terminal para Linux. Cada jogo tem a sua pasta, com a tradução, as ferramentas, um comando de instalar e desinstalar e os atalhos de dois cliques (em `atalhos/`).

| Jogo | Pasta | Comando | Estado |
|---|---|---|---|
| Warhammer 40,000: Space Marine (2011) | [`spacemarine-ptbr/`](spacemarine-ptbr/README.md) | `spacemarine-ptbr instalar\|desinstalar\|status` | pronto; [guia na Steam](https://steamcommunity.com/sharedfiles/filedetails/?id=3866491140) |
| Star Wars: Knights of the Old Republic (2003) | [`kotor1-ptbr/`](kotor1-ptbr/README.md) | `kotor1-ptbr instalar\|desinstalar\|status\|jogar` | traduzido; em teste jogando |

O que é traduzido é o texto: legendas, menus e descrições. As vozes continuam no idioma original.

## Instalar sem terminal

**Antes de baixar para Windows:** alguns antivírus acusam este programa. É um falso positivo: a Microsoft analisou a versão 1.0.0 em 30/12/2026 e respondeu que não é malware. A 1.0.1 é o mesmo programa com outro ícone, mas como é outro arquivo, que ela não analisou, o antivírus dela, que vem no Windows, ainda pode acusar. Se preferir o arquivo analisado, baixe a [1.0.0](https://github.com/mathewsfs/projeto-de-traducoes/releases/tag/v1.0.0): a tradução é a mesma. Veja [É seguro?](#é-seguro).

1. Baixe o programa: **[Windows](https://github.com/mathewsfs/projeto-de-traducoes/releases/latest/download/traducoes-ptbr-windows.exe)** ou **[Linux](https://github.com/mathewsfs/projeto-de-traducoes/releases/latest/download/traducoes-ptbr-linux.tar.gz)**.
2. Abra. No Linux, antes é preciso extrair o `.tar.gz`; o programa é o arquivo `traducoes-ptbr` (veja [o que o Linux precisa ter](#o-que-o-linux-precisa-ter)).
3. Escolha o jogo. A pasta dele costuma vir preenchida; se não vier, clique em "Procurar…".
4. Leia o que a janela diz que vai fazer e clique em **Instalar tradução**. Para desfazer, **Voltar ao original**.

Feche o jogo antes. Você precisa do jogo original instalado. Se uma atualização do jogo ou o "verificar arquivos" da loja devolver o inglês, é só instalar de novo.

O Space Marine é conferido com a versão da Steam, e o KOTOR com a da Amazon. No KOTOR de outra loja (Steam, GOG), o programa só instala se o texto em inglês for o mesmo; se não for, ele avisa e não mexe em nada.

### O que o Linux precisa ter

- PC de 64 bits (x86_64) e glibc 2.35 ou mais nova (Ubuntu 22.04 em diante, ou distribuição da mesma época ou mais nova).
- Uma área de trabalho aberta, em Wayland ou X11, com `libwayland-client` ou `libX11` e `libxkbcommon` (no X11, também `libxkbcommon-x11`, `libXcursor`, `libXi` e `libX11-xcb`). As distribuições de mesa comuns já trazem.
- Para o botão "Procurar…": o portal de arquivos da área de trabalho ou o `zenity`. Sem nenhum dos dois, digite ou cole o caminho no campo "Pasta do jogo".

O programa não precisa de Python nem de outra instalação. Se a janela não abrir, ele diz o motivo no terminal.

### É seguro?

- **O que ele faz:** troca só os arquivos que a janela mostra antes de você clicar: no KOTOR, o de texto; no Space Marine, o de texto e o da fonte (para o til aparecer). Antes disso guarda uma cópia dos originais. Depois, a janela lista o que foi trocado e criado.
- **O que ele não faz:** não acessa a internet, não pede senha e não instala nada no sistema.
- **O que fica no computador:** o programa é um arquivo só, e não se desempacota em lugar nenhum para rodar. A cópia dos originais e uma anotação do que foi instalado ficam em `%LOCALAPPDATA%` no Windows e em `~/.local/share` no Linux, nas pastas `kotor1-ptbr` e `spacemarine-ptbr`. Depois de **Voltar ao original**, pode apagar essas pastas e o programa.
- **Administrador:** só se o jogo estiver numa pasta protegida do Windows, e nesse caso o programa avisa. Se o Windows pedir a senha de outra conta, a cópia dos originais e a anotação ficam no perfil dela.
- **De onde vem:** o arquivo para baixar é montado pelo GitHub a partir do código desta página, que qualquer pessoa pode ler.
- **Alerta de antivírus:** alguns antivírus acusam o programa para Windows. É um falso positivo: enviamos a 1.0.0 à Microsoft, e ela respondeu que não é malware. Bkav, Google e Ikarus acusam a 1.0.0 e a 1.0.1: a resposta é só da Microsoft, e só sobre a 1.0.0. O código é aberto e o relatório do VirusTotal é público: o link fica nas notas de cada versão. O Windows pode bloquear o download, apagar o arquivo ou mostrar o nome de uma ameaça. Se isso acontecer, não rode o programa e [avise a gente](https://github.com/mathewsfs/projeto-de-traducoes/issues/new?template=problema.yml). O programa ainda não foi usado por ninguém num PC com Windows.
- **"O Windows protegeu o computador"** é outro aviso: ele fala de programa pouco conhecido, sem assinatura digital paga, e não dá nome de ameaça. Só nesse caso, clique em "Mais informações" e depois em "Executar assim mesmo".
- Prefere não rodar o programa pronto? No Linux dá para instalar pelo terminal, com o código aberto na sua frente (abaixo).

### Licenças de terceiros

O programa leva dentro bibliotecas de código aberto, as fontes Noto Sans e Cantarell e protocolos do Wayland. Os textos das licenças estão em [`instalador-rust/LICENCAS-DE-TERCEIROS.txt`](instalador-rust/LICENCAS-DE-TERCEIROS.txt), dentro do `.tar.gz` do Linux e na página de cada versão.

## Achou um problema ou quer pedir uma tradução?

- [Achei um problema](https://github.com/mathewsfs/projeto-de-traducoes/issues/new?template=problema.yml): o programa não funcionou, ou há erro no texto traduzido.
- [Quero pedir uma tradução](https://github.com/mathewsfs/projeto-de-traducoes/issues/new?template=traducao.yml).

É preciso ter uma conta gratuita no GitHub. Sem conta, dá para falar nos [comentários do guia do Space Marine na Steam](https://steamcommunity.com/sharedfiles/filedetails/?id=3866491140), também sobre o KOTOR.

## Pelo terminal

No Linux. Você precisa do jogo original instalado e de Python 3 (o do Space Marine também usa Pillow).

```
git clone https://github.com/mathewsfs/projeto-de-traducoes.git
cd projeto-de-traducoes
for g in spacemarine-ptbr kotor1-ptbr; do ln -s "$PWD/$g/$g" ~/.local/bin/$g; done
kotor1-ptbr instalar
```

- Feche o jogo antes de instalar ou desinstalar.
- O instalador guarda os arquivos originais em `~/.local/share/<projeto>/original/` e o `desinstalar` os devolve.
- Cada comando procura o jogo sozinho: o do Space Marine na Steam; o do KOTOR usa a cópia já traduzida ou a do Heroic, depois a da Steam, e diz qual pasta usou. Para outra pasta, use `SPACEMARINE_DIR` ou `KOTOR1_DIR`.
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
- Para a janela: um módulo em `instalador-rust/src/jogos/` com o nome do jogo, os arquivos, os hashes e a montagem, incluído em `all()` (`jogos/mod.rs`). A tradução entra no programa por `include_str!` do `traducao/ptbr.tsv`.
- Para os comandos de terminal: o arquivo correspondente em `instalador/jogos/` (e, se tiver ferramentas próprias, a pasta delas em `instalador/__init__.py`). Os testes de `instalador-rust/` conferem que os dois lados dizem a mesma coisa; por isso o jogo precisa existir nos dois.
- `atalhos/` com os atalhos de clique.
- Um `README.md`.

Depois acrescente a linha na tabela acima.
