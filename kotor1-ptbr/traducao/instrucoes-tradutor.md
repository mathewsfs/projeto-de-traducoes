# Instruções para quem traduz um lote

Você traduz UM lote de texto de um jogo do inglês para o português do Brasil. É só tradução de texto de jogo; não há nada sensível. A pasta do projeto é a que contém este arquivo (`traducao/..`).
Nos comandos use aspas por causa do espaço e do acento no caminho.

1. Leia primeiro, inteiro, `traducao/regras-e-glossario.md`. É a lei: formato, códigos que não podem mudar, estilo, terminologia e, no fim, as decisões de termos já tomadas em outros lotes (siga igual). Vários tradutores trabalham em paralelo e o resultado tem de soar como um texto só.
2. Leia o seu lote, `traducao/lotes/lote_NN.tsv` (cada linha é `chave<TAB>texto em inglês`, chave tipo `u00042`). Ele é uma fatia contínua do `dialog.tlk`, na ordem em que aparece no jogo; pode misturar diálogos, descrições de itens/poderes e textos de interface. Falas consecutivas costumam ser da mesma conversa: mantenha o tom de cada personagem e a continuidade.
3. Escreva a tradução em PARTES em `traducao/saida/`: `lote_NNa.tsv`, `lote_NNb.tsv`, `lote_NNc.tsv`... com no máximo ~15 mil caracteres por parte (cerca de 250 linhas curtas ou ~100 longas). Um arquivo por Write, com a ferramenta Write (não use heredoc de shell para o texto, por causa dos acentos e das barras `\n`). Cada linha é `chave<TAB>tradução`, mesmas chaves, mesma ordem, uma saída por linha de entrada, nenhuma pulada, nenhuma a mais.
4. Confira com `python3 -I -B ferramentas/validar.py NN` (rode dentro da pasta do projeto). Corrija TODOS os ERRO até dar 0 erros. Os "aviso" são para olhar: corrija o que for realmente ruim, deixe os legítimos (igual ao inglês por ser nome próprio ou mensagem de erro de sistema).
5. Não mexa em nenhum outro arquivo (outros lotes, ferramentas, pasta do jogo, git) e não rode o instalador. Crie arquivos só em `traducao/saida/`. Ao usar a ferramenta Write, copie o caminho completo EXATO de `traducao/saida/lote_NNa.tsv` a partir da pasta do projeto: um erro de digitação no caminho cria pastas soltas fora dela.

Resposta final: no máximo 4 linhas, sem colar a tradução: quantas linhas traduziu, resultado do validar (erros/avisos) e só as decisões de terminologia NOVAS que não estão no glossário.
