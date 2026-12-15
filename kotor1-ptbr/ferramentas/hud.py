"""HUD da partida do KOTOR 1 em qualquer resolução.

O jogo só traz o HUD (mipc2*.gui) desenhado para 800x600, 1024x768, 1280x960 e 1600x1200, com cada botão numa
posição fixa em pixels, e escolhe o arquivo só pela largura da tela: em 1920 usa o de 1600x1200 sem ajustar (a
barra de baixo fica fora de uma tela de 1080 linhas) e em qualquer outra largura usa o de 800x600.
Aqui o HUD de 1600x1200 do próprio jogo é reposicionado para a resolução pedida; quem chama grava o resultado na
pasta Override com o nome que o jogo procura naquela largura. Só mudam os números de posição.
"""
import os
import struct

BASE = 'mipc216x12'  # o maior HUD que o jogo traz (1600x1200)
GUI = 2047  # tipo de recurso .gui no chitin.key
INT = 5  # tipo de campo do GFF gravado dentro da própria entrada (dá para trocar no lugar)


def name_for(width):
    """Nome do HUD que o swkotor.exe carrega nessa largura (mesma escolha do código em 0x597454)."""
    return {1024: 'mipc210x7', 1280: 'mipc212x9', 1600: BASE, 1920: BASE}.get(width, 'mipc28x6')


def resource(game, resref, restype=GUI):
    """Lê um recurso original do jogo (chitin.key + .bif)."""
    with open(os.path.join(game, 'chitin.key'), 'rb') as fh:
        key = fh.read()
    if key[:8] != b'KEY V1  ':
        raise ValueError('chitin.key não é um KEY V1')
    _nbif, nkey, off_bif, off_key = struct.unpack_from('<4I', key, 8)
    for i in range(nkey):
        name, rtype, resid = struct.unpack_from('<16sHI', key, off_key + i * 22)
        if rtype == restype and name.rstrip(b'\0').decode('ascii').lower() == resref:
            break
    else:
        raise KeyError(resref)
    _size, name_off, name_len, _drives = struct.unpack_from('<IIHH', key, off_bif + (resid >> 20) * 12)
    bif = key[name_off:name_off + name_len].rstrip(b'\0').decode('ascii').replace('\\', '/')
    with open(os.path.join(game, bif), 'rb') as fh:
        head = fh.read(20)
        if head[:8] != b'BIFFV1  ':
            raise ValueError(f'{bif} não é um BIFF V1')
        fh.seek(struct.unpack_from('<I', head, 16)[0] + (resid & 0xFFFFF) * 16)
        _id, data_off, size, _type = struct.unpack('<4I', fh.read(16))
        fh.seek(data_off)
        return fh.read(size)


def _controls(data):
    """Lista as posições no arquivo de LEFT, TOP, WIDTH e HEIGHT: primeiro do painel, depois de cada controle."""
    if data[:8] != b'GUI V3.2':
        raise ValueError('não é um .gui do KOTOR (GFF V3.2)')
    s_off, _, f_off, _, l_off, _, d_off, _, fi_off, _, li_off, _ = struct.unpack_from('<12I', data, 8)

    def fields(index):  # rótulo -> (tipo, valor bruto, posição do valor)
        _type, value, count = struct.unpack_from('<3I', data, s_off + index * 12)
        out = {}
        for j in [value] if count == 1 else struct.unpack_from(f'<{count}I', data, fi_off + value):
            ftype, label, raw = struct.unpack_from('<3I', data, f_off + j * 12)
            out[data[l_off + label * 16:l_off + label * 16 + 16].rstrip(b'\0').decode('ascii')] = (
                ftype, raw, f_off + j * 12 + 8)
        return out

    def extent(owner):
        ext = fields(owner['EXTENT'][1])
        assert all(ext[k][0] == INT for k in ('LEFT', 'TOP', 'WIDTH', 'HEIGHT'))
        return [ext[k][2] for k in ('LEFT', 'TOP', 'WIDTH', 'HEIGHT')]

    root = fields(0)
    out = [('', extent(root))]
    at = li_off + root['CONTROLS'][1]
    for index in struct.unpack_from(f'<{struct.unpack_from("<I", data, at)[0]}I', data, at + 4):
        ctl = fields(index)
        tag = d_off + ctl['TAG'][1]
        out.append((data[tag + 4:tag + 4 + struct.unpack_from('<I', data, tag)[0]].decode('ascii'), extent(ctl)))
    return out


def extents(data):
    """[(tag, (esquerda, topo, largura, altura))]; o primeiro, de tag vazia, é o painel inteiro."""
    return [(tag, tuple(struct.unpack_from('<i', data, p)[0] for p in pos)) for tag, pos in _controls(data)]


def place(left, top, width, height, base, new):
    """Nova posição de um controle: ele segue o canto (ou o centro) da tela em que já estava."""
    dx, dy = new[0] - base[0], new[1] - base[1]
    if width > base[0] * 0.9:  # moldura de tela inteira (margem das setas de alvo): estica junto com a tela
        return left, top, width + dx, height + dy
    cx, cy = left + width / 2, top + height / 2
    left += dx if cx > base[0] * 2 / 3 else dx // 2 if cx > base[0] / 3 else 0
    top += dy if cy > base[1] / 2 else 0
    return left, top, width, height


def relayout(data, width, height):
    """Devolve o .gui com o painel no tamanho (width, height) e cada controle no lugar correspondente."""
    out = bytearray(data)
    (_, root), *controls = _controls(data)
    base = tuple(struct.unpack_from('<i', data, p)[0] for p in root[2:])
    for pos, value in zip(root[2:], (width, height)):
        struct.pack_into('<i', out, pos, value)
    for _tag, pos in controls:
        old = (struct.unpack_from('<i', data, p)[0] for p in pos)
        for p, value in zip(pos, place(*old, base, (width, height))):
            struct.pack_into('<i', out, p, value)
    return bytes(out)
