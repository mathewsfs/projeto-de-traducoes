"""Patch do swkotor.exe (versão Amazon/Heroic, PE32) para aceitar qualquer resolução.

O original só aceita 800x600, 1024x768, 1280x960 e 1600x1200: qualquer outra no swkotor.ini cai em 800x600,
e o menu de Opções só lista essas quatro. Os três primeiros patches trocam um `cmp` por um `jmp` curto sobre a
lista fixa; o quarto troca o nome do menu principal usado em largura fora da lista.
Só mexe nesses bytes e confere que são os esperados antes de gravar.
"""

TEXT_VA, TEXT_RAW = 0x401000, 0x400  # onde a seção .text começa na memória e no arquivo

# (endereço virtual, bytes originais, bytes novos, o que faz)
PATCHES = [
    (0x4E811C, bytes.fromhex('3d20030000'), bytes.fromhex('eb4a909090'),
     'leitura do swkotor.ini: não troca por 800x600 quando a resolução está fora da lista'),
    (0x5F3B0A, bytes.fromhex('81f920030000'), bytes.fromhex('eb5990909090'),
     'menu de Opções: lista qualquer modo de 32 bits e 60 Hz ou mais'),
    (0x5F3D20, bytes.fromhex('3d20030000'), bytes.fromhex('eb55909090'),
     'menu de Opções: lista qualquer modo de 32 bits sem taxa definida'),
    # Em largura fora da lista (800, 1024, 1280, 1600, 1920) o jogo carrega o "mainmenu" genérico e desliga o bit 0 do
    # painel: desenha a caixa centrada como 800x600 e testa o mouse como 640x480, 80x60 px fora do lugar.
    (0x59581A, bytes.fromhex('b870408600'), bytes.fromhex('b810678700'),
     'menu principal: em largura fora da lista usa o menu de 1600x1200, com o mouse no lugar certo'),
]


def offset(va):
    return va - TEXT_VA + TEXT_RAW


def state(data):
    """'original', 'patched', 'parcial' (versão anterior deste patch) ou 'desconhecido' (outro executável)."""
    found = set()
    for va, old, new, _ in PATCHES:
        chunk = data[offset(va):offset(va) + len(old)]
        found.add('original' if chunk == old else 'patched' if chunk == new else 'desconhecido')
    return found.pop() if len(found) == 1 else 'desconhecido' if 'desconhecido' in found else 'parcial'


def apply(data, revert=False):
    """Devolve o executável com o patch (ou sem ele, com revert=True)."""
    want = 'patched' if revert else 'original'
    if state(data) not in (want, 'parcial'):
        raise ValueError(f'executável não está {want}: {state(data)}')
    out = bytearray(data)
    for va, old, new, _ in PATCHES:
        out[offset(va):offset(va) + len(old)] = old if revert else new
    return bytes(out)
