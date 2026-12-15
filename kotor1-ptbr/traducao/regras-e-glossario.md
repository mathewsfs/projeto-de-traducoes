# KOTOR 1 pt-BR: regras e glossário

Vale para todos os lotes. Vários tradutores trabalham em paralelo e o resultado tem de soar como um texto só. Siga à risca.

## Formato

- Entrada: `lotes/lote_NN.tsv`. Cada linha é `chave<TAB>texto em inglês`, com a chave no formato `u00042`.
- Saída: `saida/lote_NN.tsv`, uma linha `chave<TAB>tradução` por linha de entrada, com as mesmas chaves e na mesma ordem. Não pule linha, não junte linhas, não acrescente cabeçalho nem comentário.
- A tradução nunca pode ter TAB nem quebra de linha de verdade. O texto `\n` (barra invertida + n) é a quebra de linha do jogo: copie no mesmo número de vezes e mais ou menos no mesmo lugar.
- Cada linha é uma fala, um rótulo ou uma descrição independente. Traduza uma por vez, sem juntar com a vizinha.
- Alfabeto: só ASCII e as letras do português (á à â ã é ê í ó ô õ ú ü ç e as maiúsculas). Use aspas e apóstrofo retos (`"` e `'`) e `-`, `...` (três pontos) no lugar de `—` e `…`. Nada de emoji nem outros símbolos.

## O que NÃO pode mudar

- Códigos entre `< >`: `<FullName>`, `<FirstName>`, `<CUSTOM0>`...`<CUSTOM51>`, `<abutton>`, `<ActionDown>` e todos os parecidos. O jogo troca cada um por um valor na hora. Copie idêntico, a mesma quantidade de vezes. A ordem pode mudar se a frase em português pedir.
- `<CUSTOMn>` costuma ser nome de planeta, de item ou de personagem. Escreva a frase de modo que sirva para qualquer nome (não flexione o artigo que vem colado: "em <CUSTOM0>", não "no <CUSTOM0>").
- `< Enter text here >` e variantes: traduza só o texto de dentro e mantenha os sinais: `< Digite o texto aqui >`.
- Números, `+1`, `%`, `[ ]`, `( )` e `{ }`: mesma quantidade de cada um.
- Linhas de erro de sistema ("ERROR: UNEXPECTED CHARACTER"), "Bad StrRef" e parecidos: copie sem traduzir.
- Se o original estiver em MAIÚSCULAS (menus, títulos), mantenha em MAIÚSCULAS.
- Menus e botões curtos devem continuar curtos: o espaço na tela é pequeno. Até 25 caracteres, tente não passar de 30% a mais que o inglês.

## Marcas de escolha de diálogo (traduza a palavra, mantenha os colchetes)

| Inglês | Português |
|---|---|
| [Success] / [SUCCESS] | [Sucesso] / [SUCESSO] |
| [Failure] / [FAILURE] | [Falha] / [FALHA] |
| [Persuade] | [Persuadir] |
| [Force Persuade] | [Persuasão da Força] |
| [Computer] | [Computador] |
| [CONTINUE] | [CONTINUAR] |
| [Intimidate], [Lie] e outras | traduza a palavra, mantenha os colchetes |

## Estilo

- Português do Brasil natural, de jogo de fantasia espacial: claro, sem gíria moderna e sem tradução travada palavra por palavra.
- Trate por "você". Jedi e Sith, mais formais; contrabandistas, soldados e mercenários, mais diretos. Dark Malak e Darth Revan falam de forma solene e ameaçadora.
- Respeite o gênero do falante sempre que a frase der pista; quando o jogador for o sujeito (o texto vale para homem e mulher), use a forma neutra ou o masculino.
- Mantenha o tom de cada personagem: Carth é direto e cansado, Bastila é rígida e formal, Canderous é brutal, T3-M4 e HK-47 (droides) têm jeito próprio (HK-47 chama o jogador de "Mestre" e as pessoas de "carne" em tom debochado).
- Tradução de descrição de item, talento e poder: imperativo curto ou frase direta, mesma estrutura em todos.

## Terminologia

### Ficam em inglês (nomes próprios)

Revan, Malak, Bastila, Carth, Canderous, Jolee, Juhani, Mission, Zaalbar, HK-47, T3-M4, Davik, Brejik, Trask e todos os nomes de personagens.
Planetas e lugares: Taris, Dantooine, Kashyyyk, Manaan, Korriban, Tatooine, Telos, Ahto City, Star Forge, Ebon Hawk, Endar Spire, Leviathan, Czerka (Corporation), Vulkars, Hidden Beks, Black Vulkars, Sand People, Rakata, Genoharadan, Pazaak, Padawan, Twi'lek, Rodian, Selkath, Hutt, Wookiee, Gamorrean, Duros, Ithorian (nomes de espécies).

### Traduza sempre assim

| Inglês | Português |
|---|---|
| the Force | a Força |
| Jedi | Jedi (invariável: "os Jedi") |
| Sith | Sith (invariável: "os Sith") |
| Jedi Council | Conselho Jedi |
| Jedi Order | Ordem Jedi |
| Jedi Knight / Master | Cavaleiro Jedi / Mestre Jedi |
| Jedi Guardian / Sentinel / Consular | Guardião Jedi / Sentinela Jedi / Consular Jedi |
| Dark Side / Light Side | Lado Sombrio / Lado da Luz |
| Dark Lord | Lorde Sombrio |
| Dark Jedi | Jedi Sombrio |
| Republic / the Republic | República / a República |
| lightsaber | sabre de luz |
| blaster | blaster |
| droid | droide |
| Mandalorian(s) | Mandaloriano(s) |
| Temple, Enclave | Templo, Enclave |
| Upper City / Lower City / Undercity | Cidade Alta / Cidade Baixa / Subterrâneo |
| Credits | créditos |
| Hit Points / Vitality | Pontos de Vida / Vitalidade |
| Force Points | Pontos de Força |
| Experience | Experiência |
| Level | Nível |
| Feat(s) | Talento(s) |
| Skill(s) | Perícia(s) |
| Power(s) | Poder(es) |
| Class | Classe |
| Soldier / Scout / Scoundrel | Soldado / Batedor / Patife |

### Atributos

Strength Força · Dexterity Destreza · Constitution Constituição · Intelligence Inteligência · Wisdom Sabedoria · Charisma Carisma.

### Perícias

Computer Use Uso de Computador · Demolitions Demolições · Stealth Furtividade · Awareness Percepção · Persuade Persuasão · Repair Reparo · Security Segurança · Treat Injury Tratar Ferimentos.

### Salvamentos e combate

Fortitude Fortitude · Reflex Reflexos · Will Vontade · Defense Defesa · Attack Ataque · Damage Dano · Critical Strike Golpe Crítico.

## Poderes da Força

Traduza o nome ("Force Push" → "Empurrão da Força", "Force Jump" → "Salto da Força", "Force Lightning" → "Raio da Força", "Heal" → "Cura", "Stun" → "Atordoar", "Affect Mind" → "Influenciar Mente"). Seja igual em todo o jogo: use sempre o mesmo nome em menu, descrição e fala. Em caso de dúvida, prefira o termo oficial brasileiro de Star Wars e o mais curto.

## Se tiver dúvida

Escolha uma opção e siga em frente; uma linha estranha se corrige depois. Não deixe linha vazia nem em inglês por dúvida.

## Decisões já tomadas nos lotes 01, 12 e 37 (siga igual)

**Poderes e talentos:** Cure → Cura Leve; Heal → Cura. Categorias: Alter → Alteração, Control → Controle, Sense → Sensibilidade. Poderes "Advanced" abreviam para "Av." quando o espaço é curto ("Salto da Força Av."). DC → CD. Saving throw → teste de resistência. Flurry → Saraivada; Power Blast → Disparo Poderoso; Sniper Shot → Tiro de Precisão; Gear Head → Mecânico; Quarter Staff → Cajado; Stun Baton → Bastão Atordoante. Spikes: "spikes de computador", "spikes de segurança", "spikes de programação"; medpac fica "medpac".

**Interface e tutorial:** telas EQUIPAMENTO, INVENTÁRIO, MAPA, MISSÕES. Controles: "direcional", "analógicos", "gatilhos", "botão [BRANCO]", "botão preto"; `[START]` e `"BACK"` ficam como no original. quickslot → slot rápido; SPIKE REJECTION → REJEIÇÃO DE SPIKE; action queue → fila de ações; slice (computador) → invadir. "Return to Hideout" → "Voltar ao Esconderijo"; "Transit Back" → "Transporte de Volta".

**Pazaak:** STAND → PARAR; END TURN → ENCERRAR O TURNO; BUST → ESTOURO; set → rodada; hand → MÃO.

**Personagens e criaturas:** HK-47 chama o jogador de "Mestre" e as pessoas de "a carne" (meatbag); prefixos "Observação:", "Resposta:", "Réplica:", "Comentário:". Carth e Jolee: feminino só onde o inglês marca. O nome é "Nettick" (não "Nettic").

**Lugares e coisas:** Outcasts → Párias (Infected Outcasts → Párias Infectados). Shadowlands, Hrakert Rift, Exchange, Jawa, sandcrawler, kolto, Edean, Katarn, Wroshyr, Shyriiwook ficam em inglês ("nas Shadowlands", "a Exchange"). Dune Sea → Mar de Dunas; Star Map → Mapa Estelar; "X's Bounty" → "Recompensa por X". swoop é feminino ("sua swoop"), speeder é masculino. stealth field generator → gerador de campo de camuflagem; stealth device → dispositivo de camuflagem. Republic Fleet ensign → alferes da Frota da República; escape pod → cápsula de fuga; Sith soldiers → soldados Sith. Basic (idioma) → Básico.

**Chaves técnicas** (nomes de script como `ebo40_carthtlk`, `end_trig03`): copie sem traduzir.

**Do lote 09:** `[Lie]` → `[Mentir]`. "Mestre" com maiúscula só no vocativo de HK-47 e títulos; vocativo genérico fica minúsculo ("mestre Jedi"). Battle Meditation → Meditação de Batalha; Outer Rim → Orla Exterior; High Council → Alto Conselho; Chronicler → Cronista; slavers → traficantes de escravos; Mandalorian raiders → saqueadores Mandalorianos; Dark Master → Mestre Sombrio; Jedi Droid → Droide Jedi; Sparring Droid → Droide de Treino; kath hounds → cães kath; kinrath spiders → aranhas kinrath; "Master" de mulher (Yuthura) → Mestra Sith. Falas sobre o jogador/Revan: evite marcar o gênero quando der (o jogador pode ser homem ou mulher).

**Dos lotes 02, 03, 05, 06 e 08:**
- Combate e fichas: Take 20 → Escolher 20; Hit Die / Force Die → Dado de Vida / Dado de Força; "Proficiência em ..."; "mod. de Int"; stealth mode → Modo Furtivo; "(roll ...)" → "(rolagem ...)". Rótulos de dano do registro de combate: "<CUSTOM0> de fogo", "<CUSTOM0> físico". Tipos de dano: Frio, Calor, Perfurante, Íon, Sônico, Energia, Veneno. Descrição de arma: "Save:" → "Resistência:", "Secondary:" → "Secundário:", "Special:" → "Especial:", "sec" → "s", "off hand" → "mão secundária", "Upgradeable, Melee" → "Aprimorável, Corpo a Corpo", "Upgrade Item, Lightsaber" → "Item de Aprimoramento, Sabre de Luz". vibroblade → Vibrolâmina; vibrosword → Vibroespada; "Brand" (espada) → Lâmina; cortosis weave → trama de cortosis.
- Geografia e história: Outer Rim → Orla Exterior; Core Worlds → Mundos do Núcleo; "the Core" → o Núcleo; Mandalorian Wars → Guerras Mandalorianas; Sith Wars → Guerras Sith; Sith Lord → Lorde Sith; Sith Interdicter → Interdictor Sith; Sith Jedi → Jedi Sith. Lightsaber/saber → sabre. bond → vínculo.
- Criaturas e povos em inglês: Basilisk (masculino: "os Basilisk"), Padawan (masculino), Cathar (invariável), Gamorrean (invariável), Sand People, iriaz, rakghoul/Rakghoul, bantha, uller, rancor, tach, kath hound, kinrath, Dimeanos (dimeanos). Big Z fica em inglês. Ahlan Matale: grafia "Ahlan" sempre.
- Gírias e comidas: head-tails → lekku; core-slime → verme; Hutt-spawn → cria de Hutt; bantha poo-doo → cocô de bantha; Tarisian ale → cerveja tarisiana; tach glands → glândulas de tach; good riddance → ainda bem; coot (Jolee) → velho ranzinza; dammit → droga; "sister" ríspido (Carth) → "moça".
- Tratamento: Bastila no feminino; quando ela fala com o jogador sem marca de gênero, evite marcar.
- `<Sigh>` e `<snore>` são sons falados: traduza (`<Suspiro>`, `<ronco>`), diferente dos códigos `<FullName>` etc.
- Rótulos de editor ("Encontro com ...", "Novo Genérico") podem ser traduzidos; as chaves técnicas (`g_bandon`, `DarthMalak`) não.

**Do lote 07 (e correção de conflito com o lote 08):**
- Tipos de dano (forma única): Energia, Elétrico, Sônico, Frio, Calor, Contundente, Perfurante, Cortante, Íon, Veneno. Efeitos: Horror, Atordoamento, Paralisia, Lentidão.
- Estatísticas de item: "Deflexão:", "Duração:", "Dano:", "Alcance:", "Ao Acertar:", "Resistência:", "Cargas:", "Especial:". Upgradeable → Aprimorável; Ranged → À Distância; Melee → Corpo a Corpo.
- Pessoas: outsider → forasteiro; off-worlder → estrangeiro; thug → Bandido; crony → Capanga; Sith trooper → Fuzileiro Sith.
- Itens: Droid Search Scope → Detector de Busca; plating → Revestimento; keycard → Cartão-chave; breath mask → Respirador; bowcaster fica "bowcaster"; Great Hyperspace War → Grande Guerra do Hiperespaço. Arkanian, Zabrak, Echani, Verpine, Bothan, Cinnagar(an) ficam em inglês.

**Do lote 04 (HK-47):** prefixos de fala: Statement → "Declaração:", Query → "Pergunta:", Objection → "Objeção:", Explanation → "Explicação:", Qualification → "Ressalva:", Supplication → "Súplica:", Amendment → "Adendo:", Retraction → "Retratação:", Expletive → "Imprecação:", "Access complete:" → "Acesso concluído:"; Affirmative → "Afirmativo:", Negative → "Negativo:", Conjecture → "Conjectura:", Evasion → "Evasiva:", Apology → "Desculpas:", Cautionary → "Cautela:", Resignation → "Resignação:". meatbag → "carne" (plural "carnes"). Master: "Mestre" para o jogador; "mestre" minúsculo para outros donos. killer/killee → "matador/matatário" (invenção para a piada funcionar). lippy → respondão; restraining bolt → parafuso de contenção. "Bochoba" (erro do original) → "Bochaba".

**Do lote 13:** Chieftain → Chefe; mad-claw → garra-louca; Holder of the Laws → Guardião das Leis; bolt casing → estojo de virote; docking fee → taxa de atracação; "put it down" → abater; shake-down → extorsão; HK-47 "Warning:" → "Aviso:". Erros de grafia do original corrigidos: Woorwil, Jarak, Rorwill.

**Do lote 10:** T3-M4 faz "Bip bip"; rótulos de emoção de droide: [Zangado], [Alarmado], [Feliz]. Bolook e Quatra: Bolook sem marca de gênero quando possível; Quatra é "Mestra". spaceport → espaçoporto; information retrieval droid → droide de recuperação de informações; hunting laser → laser de caça; slime-ball → verme; speeder e landspeeder ficam como estão; Variable → Variável; Sentry Droid → Droide Sentinela.

**Do lote 17:** prestige → prestígio; hopeful → aspirante; passcard → cartão de acesso; weapon cache → depósito de armas; captive → cativo; datapad e holocron ficam sem tradução; "os Hutts" (plural). [Whisper] → [Sussurro]; [Computer Skill] → [Perícia de Computador]. "Master Yuthura" → "Mestra Yuthura"; nomes corrigidos: Yuthura (não Yuthara), Adrenas (não Andrenas). Código dos Sith: use sempre as mesmas palavras (paixão, força, poder, vitória; "minhas correntes se rompem"; "A Força me libertará").

**Do lote 14:** Bacca's Sword → Espada de Bacca (o punho: "Punho da Espada de Bacca"); poachers → caçadores furtivos; repulsor field → campo repulsor; sonic emitter → emissor sônico; basket → cesto; climbers → escaladores; gorryl slug → lesma gorryl. Padrão "Lorde Revan". HK-47 "Cautionary:" é "Cautela:" (não "Advertência:"). Rótulos de editor (gatilhos, pontos de surgimento, rotas: "Jolee Way1", "Kinrath Spawn") ficam em inglês.

**Do lote 15:** core-rats (Czerka) → ratos da Czerka; blending field → campo de camuflagem; power cell → célula de energia; viper kinrath → kinrath víbora; kshyy vine → trepadeira kshyy; Mandalorian language → idioma Mandaloriano; starport → espaçoporto; dew farming → fazendeiro de orvalho. Grafia: "Dreshdae" (não "Dresdae"). Rótulos de editor com "Spawn" → "Surgimento" (não aparecem para o jogador).

**Do lote 11:** Builders → Construtores; Overseer → Capataz; Sandral e Matale invariáveis ("os Sandral"); "Matelle Estate" → "Propriedade dos Matale". Tipos de planeta: Estéril, Arbóreo, Vulcânico, Deserto, Pradaria, Oceânico; seed world → mundo-semente. "Upper/Lower Taris" → "Taris Alta/Baixa". Anchorhead e Dreshdae ficam em inglês. docking bay → baia de atracação; caças Sith. `[Computer Skill]` é `[Perícia de Computador]` e `[Computer]` é `[Computador]` (duas marcas diferentes).

**Do lote 16:** HK-47 "Advisement:" → "Recomendação:"; "[Persuade/Bribe]" → "[Persuadir/Subornar]". Rótulos de editor: Waypoint → Ponto de Passagem; Trigger → Gatilho; Bartender → Barman. rotgrubs → larvas podres; chamberlain → mordomo; nerf-herder → pastor de nerfs; chump → panaca; "*chuckle*" → "*risinho*"; "Hmph" → "Hmpf". Valley of the Sith Lords → Vale dos Lordes Sith; Valley of the Dark Lords → Vale dos Lordes Sombrios. sarkath, squellbug, tuk'ata ficam em inglês. notepad → datapad.

**Do lote 18:** sentient → senciente; student → aluno; "catch" (pegadinha) → "porém"; tablet → tábua. HK-47: "Análise:", "Aviso:", "Exclamação:". Enigma do droide assassino: os 8 sistemas têm nomes fixos ("Matriz de Combate", "Núcleo", "Sistemas Cognitivos"...); use sempre os mesmos se aparecerem de novo.

**Do lote 20:** Arbiter → Árbitro; your honor → Excelência; warden → diretor da prisão; Iridorian, Selkath e Echani invariáveis; fish people → povo-peixe; "Pazaak Masters" fica em inglês; Sith Embassy → Embaixada Sith; Sith Empire → Império Sith; "a Maw" fica em inglês. nerf-herder / nerfherder → "pastor de nerfs" (plural sempre). Sunry "cripple": "inválido" em fala neutra, "aleijado" só nas falas desdenhosas do juiz.

**Do lote 21:** Hero's Cross → Cruz do Herói; Sector Champion → Campeão do Setor; Round Three → Rodada Três; Racers' Lounge → Salão dos Pilotos; Ahto East → Ahto Leste; autoprint → autógrafo; Kessel spice → spice de Kessel; Firaxian Tooth e firaxans ficam em inglês; Rodian (plural "Rodians"), Aqualish invariáveis. Falas especiais: o Viglo bêbado fala com "sh"; Gluupor e Hukta Jax falam em infinitivo ("Gluupor ver Sunry...").

**Do lote 22:** tiers → categorias; swoop boosters → impulsores de swoop; Course Regulator → Regulador da Pista; Maintenance Officer → Oficial de Manutenção; Swoop Records Panel → Painel de Recordes de Swoop; rail-rat → rato de trilho; "Hukta Dax" (erro do original) → Hukta Jax. Terminal: SPIKES REJECTED → SPIKES REJEITADOS; COMMAND QUERY → CONSULTA DE COMANDO; layout → planta; landing bay → baia de pouso; matrizes ADITIVA, SUBTRATIVA, MULTIPLICATIVA, DIVISIVA, EXPONENCIAL, LOGARÍTMICA; Hrakert Research Station → Estação de Pesquisa Hrakert; "Manaan - West Central" → "Manaan - Centro-Oeste". firaxan sharks → tubarões firaxan; Sith Master → Mestre Sith (Mestra Sith se a personagem for mulher); constable → guarda.

**Do lote 25:** aliens → alienígenas; Anti-Alien League → Liga Anti-Alienígena; Mysterious Stranger → Estranho Misterioso; death match → luta até a morte; Equipment Emporium → Empório de Equipamentos; "your Sithness" → "Vossa Sithidade"; finder's fee → comissão; rakghoul serum → soro de rakghoul. Sarna (oficial Sith) é feminina.

**Do lote 19:** brig → "prisão" (com POPA, BOMBORDO, ESTIBORDO); `[Droid Skill]` → `[Perícia de Droide]`; SYSTEM OVERRIDE → "CONTROLE DO SISTEMA ASSUMIDO"; armory → arsenal; airlock → eclusa. "Iridonian" é a mesma coisa que "Iridorian": use "Iridorian". Jolee chama o jogador de "jovem" (kid), serve a qualquer gênero. Prisioneiros quebrados (Rodian, Gamorrean) falam com verbo no infinitivo.

**Do lote 23:** Mysterious Stranger → "Estranho Misterioso" (tratamento "Estranho"); Mysterious Man → "Homem Misterioso". Hrakert Facility → Instalação Hrakert; "o Rift" fica em inglês. purchase permit → permissão de compra; kolto harvester → coletor de kolto; passcode → código de acesso; "Republics" (insulto Sith) → "republicanos"; HK-47 "Suggestion:" → "Sugestão:"; shell-fish → moluscos; pin → broche; durasteel, Hydrolium, sangen e firaxa ficam sem tradução.

**Do lote 26:** dueling ring → ringue de duelos; Duel Organizer → Organizador de Duelos; purse → bolsa; tap room → bar; pretenders → farsantes; Spice Merchant → Mercador de Spice; Queen of Mean → Rainha da Maldade; "Two-Fingers" fica em inglês; Rodian e Iridorian ficam em inglês.

**Do lote 24:** shlummie → "ralé" (fala de bêbado com "sh": ishe, eshtas, reshpeito); swoop droid → "droide swoop"; painel de pressão do kolto: container pod → "cápsula de contenção", injector pod → "cápsula do injetor", container → "recipiente", harvester → "máquina de colheita", vent → "duto"; override → "anulação". Kadir é "zelador".

**Do lote 28:** up-worlder → "forasteiro" (vocativo) ou "gente da superfície" (genérico); up-world → "mundo de cima"; Promised Land → "Terra Prometida"; rakghoul disease → "doença rakghoul"; Rukil Wrinkle-Skin → "Rukil Pele-Enrugada"; Iridian Plague → "Peste Iridiana"; pen → "cercado". Corridas: rookie → novato; winner's circle → pódio; heat → bateria; race announcer → locutor da corrida; prototype accelerator → acelerador protótipo. Falas de debug em leet ("n00b", "h4kz0rz") ficam em leet.

**Do lote 27:** permacrete → permacreto; bounty office → escritório de recompensas; bounty hunter → caçador de recompensas; Duel Announcer → Locutor do Duelo; Race Announcer → Locutor da Corrida; Black Vulkar, Hidden Bek, Beks ficam em inglês com plural em português ("os Hidden Beks"); Bouncer → Segurança; "Davik's Agent" → "Agente de Davik"; Coruscant granite slug → lesma de granito de Coruscant; ronto fica em inglês.

**Do lote 29:** Outcast (singular) → "Pária"; Bek spy → "espião Bek"; Pleasure Slave → "Escravo de Prazer"; Bouncer Droid → "Droide Segurança".

**Do lote 30:** wraid, krayt, womp rat ficam em inglês; moisture farm → fazenda de umidade; Eastern Dune Sea → Mar de Dunas Oriental; o Jawa Iziz chama os Sand People de "Povo da Areia" (os outros dizem "Sand People"); HK-47 "Translation:" → "Tradução:"; DROID REPAIR SKILL → PERÍCIA DE REPARO DE DROIDE; Hunter's Lodge → Alojamento de Caça.

**Do lote 33:** Bounty Writ → "Licença de Caça"; moisture vaporator → vaporador de umidade; gaffi stick → bastão gaffi; Representative Kiosk → Quiosque de Representantes; Protocol Officer → Oficial de Protocolo. Enigma dos droides K-X12d: sequências numéricas ficam iguais.

**Do lote 31:** dewback e "humee" (fala dos Gamorreans) ficam em inglês; "dragão krayt", "pérola de dragão", "placa de wraid", "canhões automáticos" (autoguns), "oficial da alfândega", "fazendeiro de umidade", "Orla Galáctica", "encouraçado Sith" (dreadnaught), "baia". Gamorreans falam com verbo no infinitivo ("Você ir embora"); "*snort*" → "*grunhido*"; "*squee*" → "*guincho*". HK-47: Disclosure → "Revelação:", Request → "Pedido:", Extrapolation → "Extrapolação:", Refusal → "Recusa:", Assurance → "Garantia:".

**Do lote 32:** racing bonds / Race Bond → "títulos de corrida" / "Título de Corrida"; swoop-jock → piloto de swoop; bike → swoop; rec-run → corrida recreativa; Fazza's lodge/club → "alojamento do Fazza"; Swoop Groupie → "Fã de Swoop"; "Jawas" no plural sem aportuguesar; HK-47 "Threat:" → "Ameaça:".

**Do lote 34 (HK-47 e Rakata):** HK-47 mais prefixos: Protocol → "Protocolo:", Conciliatory → "Conciliação:", Interjection → "Interjeição:", Result → "Resultado:", Clarification → "Esclarecimento:", Criticism → "Crítica:", Obedient → "Obediência:", Doubting/Doubtful → "Dúvida:", Obvious → "Óbvio:", Editing → "Edição:", Impatience → "Impaciência:", Disgust → "Desgosto:", Commentary → "Comentário:", Agreement → "Concordância:", Hypothesis → "Hipótese:". Sand People/Tatooine: Storyteller → Contador de Histórias; bantha fodder → ração de bantha; bull dragon → dragão macho; the long walk → a longa caminhada. Rakata: the One → o Único; Interloper → Intruso; Elders → Anciões; the Ancients → os Antigos (Templo dos Antigos); Black/Red Rakata → Rakata Negros / Rakata Vermelhos (Guerreiro Rakata Negro, Guarda Rakata Negro); Infinite Empire → Império Infinito; disruptor field → campo disruptor; war beasts → feras de guerra; Warlords → Senhores da Guerra.

**Do lote 35:** Council of Elders → Conselho dos Anciões; Conch Shell → Concha de Búzio; Portcullis → Rastrilho; Wraid Keeper → Tratador de Wraid; Star Gem → Gema Estelar; taint → mancha; flyboy → pilotinho; `[Repair Droid]` → `[Reparo de Droide]`. Rótulos de equipamento: Cabeça, Braço Esquerdo/Direito, Arma Esquerda/Direita, Corpo, Mãos, Slot Rápido, Dano, Acerto, Equipar, Implante. Granadas: "Granada: Fragmentação/Atordoante/Detonador Térmico/Venenosa/Sônica/Adesiva/Cryoban/Plasma/Íons/Anti-Rancor/Fogo Sith/Cryoban Sith"; estimulante com "Duração: 120 seg".

**Tokens de gênero `<sir/madam>`, `<man/woman>` (e parecidos `<a/b>`):** o jogo troca pelo gênero do jogador; em português não funcionam. NÃO traduza nem copie o token: reescreva a frase em forma neutra ("Smart <man/woman>." → "Boa decisão." / "Sensato."; "Hello there, <sir/madam>." → "Olá."). O validador acusa ERRO se sobrar `<a/b>` na tradução.

**Do lote 38:** Elders → "Anciões" (não "Anciãos"); stowaway → clandestina; "Double-Cross" → "A Traição"; "Double-Double-Cross" → "A Contratraição"; "Red-47" fica em inglês (código que o jogador digita); Carsus → Casus; "Tuskan" fica em inglês; CR → ND (nível de desafio).

**Do lote 36:** Pazaak: side deck → "baralho auxiliar"; main deck → "baralho principal"; "Pazaak Card +N" → "Carta de Pazaak +N"; "Pazaak Deck" → "Baralho de Pazaak". Equipamento de droide: "Droid X Type n" → "X de Droide Tipo n"; "Droid Hazard Shield" → "Escudo contra Perigos". "bantha" invariável no plural ("os bantha"). Direções do mapa: N, NE, NO, S, SE, SO, L, O. Mar de Dunas Leste; Shadowlands Inferiores. Grafias fixas: Jaarak, Woorwill, Rorworr, Worrroznor.

**Do lote 39:** "Corellian Run" fica em inglês; causeway → via elevada; "Shaandar" (erro do original) → "Shaardan"; Envirosuit e Terantenek ficam em inglês.

**Do lote 40:** Cross of Glory → Cruz da Glória; Spyder Droid → Droide Spyder; Deck → Convés ("Star Forge - Convés 2", "CONVÉS DE CONTROLE"); turret → torreta; Prototype Droid → Droide Protótipo; Perlemian Trade Route → Rota Comercial Perlemiana; Infinite Empire → Império Infinito; Auto Level Up → Subir Nível Auto. Pazaak side deck é **"baralho auxiliar"** (não "lateral").

**Do lote 41:** Solo Mode → Modo Solo; Journal → Diário; workbench → bancada de trabalho; Autosave → Salvamento Automático; stim → estimulante; "On Hit" → "Ao Acertar"; SH (escudo) → ES. Talentos: Imunidade da Força: Atordoamento/Medo/Paralisia; Salto da Força Aprimorado/Mestre; Sorte do Patife (Aprimorada/Mestre); Sentido Jedi (de Cavaleiro/de Mestre); Aprimoramento de Lógica de Combate/Tática/de Droide de Batalha. Rótulos de áudio: "Ambiente", "Tema", "Batalha:".

**Do lote 42:** Ebon Hawk no feminino ("a Ebon Hawk"); cômodos: Cargo Hold → Porão de Carga, Cockpit → Cabine, Crew Quarters → Alojamentos; Galaxy Map → Mapa da Galáxia; Double Bladed Lightsaber → Sabre de Luz Duplo; Dark Jedi → Jedi Sombrio.

**Do lote 43:** Aft Brig → Prisão de Popa; Medical Bay → Baia Médica; Droid Bay → Baia de Droides; envirosuit → **"traje ambiental"** (não deixe em inglês); Power Belt → Cinto de Potência; Enforcer Vulkar → Executor Vulkar; Great Beast → Grande Fera; Sith Party → Grupo Sith; Corellian Cheek-Step → Passo Corelliano do Rebolado; "has joined your party" → "entrou no seu grupo"; PARTY SELECTION → SELEÇÃO DE GRUPO. Command Deck → **"Convés de Comando"** (Deck é sempre "Convés").

**Do lote 44:** glifos dos pilares: O Sol, A Lua, A Hélice, O Outro; "Concordância dos Anos". "Classe de Dificuldade (CD)"; skill rank → graduação; MENU DE AÇÕES; `[Force Choke]` → `[Sufocar]`; Toughness → Vigor (Aprimorado, Mestre); Dueling → Duelo. Rótulos de editor: Exit → "Saída de X", Patrol → "Patrulha de X". Os Jawas chamam os Sand People de "Gigantes da Areia".

**Do lote 47:** token (da Selkath desaparecida) → insígnia; "Ithorak Gulder" (erro do original) → Guldar; Force Kill / Force Choke → "o poder Matar" / "o poder Sufocar"; Selkath Thug → Bandido Selkath; Selkath Officer → Oficial Selkath; shapeshifter → metamorfo; "Yortal's Emporium" → Empório de Yortal; Docking Bay → Baia de Atracação.

**Do lote 45:** ON/OFF → LIGADO/DESLIGADO; "Camera Autocenter" → "Centralizar Câmera"; "Sub" → "Submarina"; Genoharadan sempre "Genoharadan", seus líderes "Overseers" → "Capatazes"; Great Hunt → Grande Caçada; terentatek em inglês e invariável; robes → mantos; "Diadema de Saresh"; Dire → Atroz. Leviathan no masculino. "(s)" de plural opcional: mantenha um par de parênteses por linha ("talento(s)").

**Do lote 46:** ICE breaker → "quebrador de ICE"; Faceless One → "o Sem-Rosto"; Dire (Katarn, Tuk'ata) → "Atroz"; Rodian e Gran quebrados falam no infinitivo.

**Do lote 49:** loremaster → "mestre do saber"; True Sea → Mar Verdadeiro; First/Second Empire → Primeiro/Segundo Império; Quick Save → Salvamento Rápido; Disengage → Desengajar; Bash → Arrombar; Force Focus → Foco da Força; Jedi Immunity → Imunidade Jedi; Baragwin fica em inglês; Stealth Unit → Unidade de Camuflagem; Spike Bin → Caixa de Spikes. Teclas: Num 1, Seta para Cima, Esc, Enter, Caps Lock.

**Do lote 50:** Trandoshan (plural "Trandoshans") e Baragwin (invariável) ficam em inglês; TARGET MENU → "MENU DE ALVO"; Friendly/Hostile → "defensivos/ofensivos"; Tool Tips → "Dicas"; footlocker → "baú de pé de cama"; poderes: [Raio da Força], [Choque], [Drenar Vida], [Ferir], [Matar], [Sufocar]; Assistant Lead Designer → "Designer-Chefe Assistente".
