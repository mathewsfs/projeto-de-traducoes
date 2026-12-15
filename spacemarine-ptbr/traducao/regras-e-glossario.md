# Tradução pt-BR do Warhammer 40,000: Space Marine (2011): regras e glossário

Este arquivo vale para todos os lotes. Siga à risca: são 10 tradutores em paralelo e o resultado tem de soar como um texto só.

## Formato

- Entrada: `lotes/lote_NN.tsv`. Cada linha é `chave<TAB>texto em inglês`, com a chave no formato `u00042`.
- Saída: uma linha `chave<TAB>tradução` por linha de entrada, com as mesmas chaves e na mesma ordem. Não pule nenhuma linha, não junte linhas e não acrescente cabeçalho nem comentário.
- A tradução nunca pode conter TAB nem quebra de linha de verdade. O texto `\n` (barra invertida + n) é um marcador do jogo: copie-o literalmente, no mesmo número de vezes e mais ou menos na mesma posição.
- Cada linha é uma legenda ou um rótulo independente na tela. Quando uma frase em inglês continua na linha seguinte ("I am all that's left, my lord," / "unless my commanders rise from the grave."), traduza mantendo a divisão: cada linha traduz só o seu pedaço e as duas, juntas, formam a frase.

## Marcadores que NÃO podem mudar

- `%QUALQUER_COISA%` (ex.: `%1TARGET%`, `%ABILITY_MELEE%`, `%1%`, `%AIM_MODE%`): copie idêntico, inclusive maiúsculas, quantas vezes aparecer. A ordem pode mudar se a frase em português pedir.
- `\n`: igual, mesma quantidade.
- `[dev]`, `[cut]`, `[1/5]`, `[L3]`, `[LS]` e números: iguais.
- Sons entre `< >` ou `[ ]` (`<scream>`, `<roar>`, `<static>`, `[scream]`): traduza a palavra e mantenha os sinais: `<grito>`, `<rugido>`, `<estática>`, `[grito]`, `<grito de fúria>`, `<risos>`, `<rugido de dor>`.
- Linhas de desenvolvimento ou de teste: copie sem traduzir. Isso vale para linhas que começam com `[dev]`, para "delete me", "test", "TBD", "placeholder" e para nomes de arquivo ou código.
- Nomes de botão e tecla (Xbox, A, B, X, Y, LB, RB, LT, RT, Shift, Ctrl, Esc, Enter, Tab, Mouse) ficam como estão.

## Estilo

- Português do Brasil natural, de jogo de ação militar sombrio e solene. Nada de gíria moderna nem de tradução literal travada.
- Trate por "você" e use "senhor" para superiores. Quem fala com Titus diz "Capitão" ou "senhor"; Leandros é formal e rígido. Os Orks falam errado e de forma bruta (em inglês, "da boyz", "we'z gonna krump 'em"): em português, faça um falar tosco equivalente ("os boyz", "nóis vai esmagá eles"), mantendo o tom cômico e agressivo.
- Mantenha MAIÚSCULAS quando o original estiver todo em maiúsculas (menus).
- Menus, botões e rótulos curtos devem ser CURTOS, porque o espaço na tela é limitado. Para um texto de até 25 caracteres, tente não passar de 30% a mais que o inglês. Exemplos: "OPTIONS" → "OPÇÕES"; "LOAD OUT" → "EQUIPAMENTO"; "QUIT" → "SAIR"; "Back" → "Voltar"; "Select" → "Selecionar"; "Accept" → "Aceitar".
- Use a pontuação do inglês (… — – ’ “ ” são permitidos). Não use emoji nem nenhum caractere fora do alfabeto latino comum com acentos do português.
- Conquistas e desafios ("Perform %1TARGET% Assists in any Multiplayer game"): no imperativo, curtos. Ex.: "Faça %1TARGET% assistências em qualquer partida multijogador".

## Terminologia (opção A: nomes próprios e equipamentos do WH40k ficam em inglês)

### FICAM EM INGLÊS (nunca traduza)

- **Facções e unidades:** Space Marine(s), Chaos Space Marine(s), Ultramarines / Ultramarine, Blood Ravens, Ork(s), Boyz, Nob, Warboss, Gretchin, Grot(s), Daemon(s), Bloodthirster, Tactical Marine, Assault Marine, Devastator (Marine), Raptor(s), Havoc(s), Librarian, Apothecary, Techmarine, Dreadnought, Valkyrie, Titan(s), Xenos, Black Templars e demais nomes de Capítulos e Legiões (Emperor's Children, Blood Disciples, Black Legion, Word Bearers, Iron Warriors…).
- **Armas e equipamentos:** Bolter, Heavy Bolter, Bolt Pistol, Storm Bolter, Stalker (Pattern) Bolter, Plasma Gun, Plasma Pistol, Lascannon, Melta Gun, Autocannon, Vengeance Launcher, Kraken Bolter, Thunder Hammer, Chainsword, Chain Axe, Power Axe, Power Sword, Daemon Maul, Jump Pack, Iron Halo, Frag Grenade(s), Krak Grenade(s), Psychic Scourge, Servo-skull / Servo Skull, Mk4/Mk6 Power Armor e outros modelos de armadura (como item).
- **Lugares e nomes:** Warp, Imperium, Graia, Forge World Graia, Manufactorum, Manufactorum Ajakis, Titan Manufactorum, Orbital Spire, Bastion Primus, Aquila Canyon, Invictus (Titan Invictus), Exterminatus, Inquisition só como nome da instituição pode virar "Inquisição" (ver abaixo), Macragge, Terra, Calth, Ultramar, e personagens (Titus, Leandros, Sidonus, Mira, Drogan, Nemeroth, Grimskull, Alexander, Benjamin…).
- **Siglas:** XP, HUD, FPS, Steam.

### TRADUZIR SEMPRE ASSIM

| Inglês | Português |
|---|---|
| Captain / Captain Titus | Capitão / Capitão Titus |
| Brother-Captain | Irmão-Capitão |
| Lieutenant / Lt. | Tenente / Ten. |
| Sergeant | Sargento |
| Brother / Battle-Brother | Irmão / irmão de batalha |
| Chapter / Chapter Master | Capítulo / Mestre do Capítulo |
| Company (Ultramarines 2nd Company) | Companhia |
| Squad (Squad Solinus) | Esquadrão (Esquadrão Solinus) |
| Inquisitor / Inquisitor Drogan | Inquisidor / Inquisidor Drogan |
| Inquisition | Inquisição |
| Emperor / the Emperor protects | Imperador / o Imperador protege |
| Imperial Guard | Guarda Imperial |
| Guardsman / Guardsmen | guarda / guardas (como título: "Guarda Alexander") |
| Commissar | Comissário |
| Chaos (sozinho, como força) | Caos (mas "Chaos Space Marines" fica) |
| Heretic(s) / Traitor(s) / Renegade(s) | herege(s) / traidor(es) / renegado(s) |
| Greenskins | peles-verdes |
| Power Source | Fonte de Energia |
| my lord | meu senhor |
| Aye | Sim / Afirmativo (conforme o tom) |
| Fury / Fury Mode | Fúria / Modo Fúria |
| Marksman Mode | Modo Atirador |
| Health | Vida |
| Armor / Armour (genérico) | Armadura |
| Audio Log | Registro de áudio |
| Duty Log | Registro de serviço |
| Personal Message | Mensagem pessoal |
| Journal / Drogan's Journal | Diário / Diário de Drogan |
| Servo Skull Collectable | Servo-skull colecionável |
| Wargear / Loadout / Load Out | Equipamento |
| Perk(s) | Vantagem(ns) |
| Killstreak | Sequência de abates |
| Kill / Kills (placar) | Abate / Abates |
| Assist(s) | Assistência(s) |
| Execute / Execution | Executar / execução |
| Multiplayer | Multijogador |
| Campaign | Campanha |
| Chapter (parte da campanha) | Capítulo |
| Checkpoint | Ponto de controle |
| Objective | Objetivo |
| Annihilation | Aniquilação |
| Seize Ground | Tomar Terreno |
| Capture and Control | Capturar e Controlar |
| Capture the Flag | Capture a Bandeira |
| Exterminatus (modo) | Exterminatus |
| Unlock / Unlocked | Desbloquear / Desbloqueado |
| Level / Rank | Nível / Patente |
| Challenge | Desafio |
| Achievement | Conquista |
| Settings / Options | Configurações / Opções |
| Brightness / Volume / Subtitles | Brilho / Volume / Legendas |
| Invert Y Axis | Inverter eixo Y |
| Sensitivity | Sensibilidade |
| Press %X% to … | Pressione %X% para … |
| Hold %X% to … | Segure %X% para … |
| Tap %X% to … | Toque %X% para … |
| Reload / Sprint / Roll / Aim / Zoom | Recarregar / Correr / Rolar / Mirar / Zoom |
| Grenade (genérico) | granada |
| Ammo | Munição |
| Melee | Corpo a corpo |
| Ranged | À distância |
| Shoulder / Torso / Backpack / Helmet | Ombreira / Torso / Mochila / Elmo |
| Vambraces / Greaves / Breast Plate / Gauntlets / Knee Pads | Braçadeiras / Grevas / Peitoral / Manoplas / Joelheiras |
| Primary / Secondary (cores) | Primária / Secundária |
| Trim / Detail (cores) | Acabamento / Detalhe |

Cores de pintura: traduza ("Desert Yellow" → "Amarelo Deserto", "Black" → "Preto", "Monochrome" → "Monocromático"). Nomes de esquemas de cor de Capítulos ou Legiões ficam em inglês.
