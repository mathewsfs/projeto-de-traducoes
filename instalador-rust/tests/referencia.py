"""O lado Python da prova: usa o instalador/ de verdade sobre entradas falsas. Chamado por contra_python.rs."""
import dataclasses
import hashlib
import json
import os
import struct
import sys
import zlib

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.realpath(__file__)))))
from instalador import deteccao, nucleo  # noqa: E402
from instalador.jogos import kotor1, spacemarine  # noqa: E402
import smfont  # noqa: E402
import tlk  # noqa: E402

GAMES = {g.key: g for g in (kotor1.GAME, spacemarine.GAME)}


def lines(path):
    with open(path, encoding='utf-8') as fh:
        for line in fh:
            if '\t' in line:
                yield line.rstrip('\n').split('\t', 1)


def breaks(pt):
    return '\n' * pt.strip().count('\\n')


def synthetic_tlk():
    """Um dialog.tlk inventado que aceita a tradução de verdade: mesmas quebras de linha em cada id."""
    rows = []
    wanted = {int(gid): pt for gid, pt in lines(kotor1.TRANSLATION)}
    for i in range(max(wanted) + 3):
        text = f' x{breaks(wanted[i])}y \n' if i in wanted else ('' if i % 3 else 'resto é “isto” …')
        if i in wanted and breaks(wanted[i]):
            text = text.strip()
        elif i in wanted:
            text = ' x y '
        rows.append({'flags': i % 8, 'res': f's{i}'.encode().ljust(16, b'\0'), 'vol': i % 5, 'pit': 1, 'len': i / 7,
                     'text': text, 'empty_off': 0 if i % 2 else 7})
    return tlk.build(0, rows)


def synthetic_ucs():
    keys = [k for k, _ in lines(spacemarine.TRANSLATION)]
    body = [f'{k}\t  Text {i} ' if i % 7 == 0 else f'{k}\tText {i}' for i, k in enumerate(keys)]
    raw = ('\ufeff' + '\r\n'.join(body + ['sem tabulação', 'fora\tNot translated', ''])).encode('utf-16-le')
    return struct.pack('<I', len(raw)) + zlib.compress(raw)


def font_tag(fid, wide):
    chars = 'AaOoNnÑñĄąĘę≈'

    def box(x, y, w, h, curve=False):
        edges = [('L', x + w, y), ('L', x + w, y + h), ('L', x, y + h), ('L', x, y)]
        if curve:
            edges[1] = ('Q', x + w + 200, y + h // 2, x + w, y + h)
        return [(x, y), edges]

    shapes, advances = [], []
    for n, c in enumerate(chars):
        low = c in 'añoąęn'
        top = -5000 if low else -7000
        glyph = [box(200 + n * 7, top, 3000 + n * 11, -top, curve=c in 'OoĘę')]
        if c in 'Ññ':
            glyph = [box(200, top, 3000, -top), box(600 + fid * 40, top - 1600, 2200, 800, curve=True)]
        if c in 'Nn':
            glyph = [box(200, top, 3000, -top)]
        if c == '≈':
            glyph = [box(100 + i * 10, -3000 + i * 40, 2500, 300, curve=True) for i in range(60)]
        shapes.append(smfont.write_glyph(glyph))
        advances.append(4000 + n)
    n = len(chars)
    size, fmt = (4, '<I') if wide else (2, '<H')
    offs, pos = [], (n + 1) * size
    for s in shapes:
        offs.append(pos)
        pos += len(s)
    tag = struct.pack('<HBB', fid, 0x80 | 0x04 | (0x08 if wide else 0), 1) + bytes([4]) + b'fnt\0' + struct.pack('<H', n)
    tag += b''.join(struct.pack(fmt, o) for o in offs + [pos]) + b''.join(shapes)
    tag += b''.join(struct.pack('<H', ord(c)) for c in chars)
    tag += struct.pack('<hhh', 8000, 2000, 0) + struct.pack(f'<{n}h', *advances)
    return tag + bytes(n) + b'\x00\x00'


def synthetic_oppc():
    """Pacote OBPK inventado, com fonte, atlas e o resto no lugar que o fonte.py espera."""
    import fonte
    fids = (1, 2)
    glyphs, fonts = [], []
    for fid in fids:
        mapping = []
        for n in range(13):
            x, y = 8 + n * 70, 8 + (fid - 1) * 130
            l, t, r, b = x + 0.25, y + 0.5, x + 40 + n % 3 * 2.5, y + 100
            mapping.append((n, len(glyphs)))
            glyphs.append([l / 1024, t / 512, r / 1024, b / 512, (l + 2.5) / 1024, (b - 10.5) / 512])
        fonts.append((fid, mapping))
    tex = struct.pack('<IH', 9, 14) + bytes([3]) + b'f0\0' + struct.pack('<HHBHH', 1024, 512, 1, 64, len(glyphs))
    tex += b''.join(struct.pack('<6f', *g) for g in glyphs) + struct.pack('<H', len(fonts))
    for fid, mapping in fonts:
        tex += struct.pack('<HH', fid, len(mapping)) + b''.join(struct.pack('<HH', a, b) for a, b in mapping)

    head = b'GFX\x08' + bytes(4) + bytes([0x00]) + struct.pack('<HH', 0x1800, 1)
    tags = [[75, font_tag(fid, fid == 2), True] for fid in fids] + [[1002, tex, False]]
    used = len(smfont.join_tags(head, tags + [[0, b'', False]]))
    tags += [[777, bytes(fonte.GFX_LEN - used - 6), True], [0, b'', False]]
    gfx = smfont.join_tags(head, tags)
    assert len(gfx) == fonte.GFX_LEN

    header = (struct.pack('<4s7I44x', b'DDS ', 124, 0x1007, 512, 1024, 524288, 0, 0)
              + struct.pack('<2I4s5I', 32, 4, b'DXT5', 0, 0, 0, 0, 0) + struct.pack('<5I', 0x1000, 0, 0, 0, 0))
    blocks = bytearray()
    for by in range(128):
        for bx in range(256):
            if by < 69:  # área ocupada: os dois modos de alfa do DXT5, com todos os índices
                a, b = (bx * 7 + by) % 256, (by * 11 + bx * 3) % 256
                blocks += bytes([a, b]) + bytes((bx + by * k + k) % 256 for k in range(6)) + bytes(8)
            else:
                blocks += bytes(16)
    dds = header + bytes(blocks)
    assert len(dds) == fonte.DDS_LEN
    blob = bytearray(fonte.GFX_OFF + fonte.GFX_LEN + 100)
    blob[fonte.GFX_OFF:fonte.GFX_OFF + fonte.GFX_LEN] = gfx
    blob[fonte.DDS_OFF:fonte.DDS_OFF + fonte.DDS_LEN] = dds
    head = (b'OBPK' + bytes(4092) + struct.pack('<I', len(blob)))
    return head + zlib.compress(bytes(blob), 6)


def write(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'wb') as fh:
        fh.write(data)


def test_game(key, shas):
    """O jogo de verdade, com os SHA-256 das entradas inventadas."""
    g = GAMES[key]
    return dataclasses.replace(g, files=tuple(dataclasses.replace(f, sha=s) for f, s in zip(g.files, shas)))


def act(request):
    """Uma ação sobre um jogo; devolve a situação, a recusa, a lista e o texto de antes do clique."""
    g = test_game(request['game'], request['shas'])
    folder, data, action = request['folder'], request['data'], request['action']
    if 'folder_hex' in request:  # nome que não é UTF-8 não cabe no JSON
        folder = os.fsdecode(bytes.fromhex(request['folder_hex']))
    if 'text_sha' in request:  # "outra loja" com as entradas inventadas
        expected = request['text_sha']
        g = dataclasses.replace(g, accepts=lambda name, content: kotor1.accepts(name, content, expected))
    out = {}
    done = []
    if action in ('install', 'uninstall'):
        fn = nucleo.install if action == 'install' else nucleo.uninstall
        try:
            out['message'] = fn(g, folder, data, running=lambda p: False, done=done)
        except nucleo.InstallError as exc:
            out['refused'] = str(exc)
    st = nucleo.status(g, folder, data)
    out['status'] = [st.code, st.message, st.can_install, st.can_uninstall]
    out['report'] = nucleo.report(done)
    out['describe'] = nucleo.describe(g, folder, data)
    return out


def main():
    command, args = sys.argv[1], sys.argv[2:]
    if command == 'games':
        print(json.dumps([
            {'key': g.key, 'title': g.title, 'files': [[f.name, f.rel, f.sha] for f in g.files], 'process': g.process,
             'repair': g.repair, 'steam_dir': g.steam_dir, 'other_dirs': list(g.other_dirs),
             'markers': list(g.markers), 'accepts': g.accepts is not None} for g in GAMES.values()]
            + [{'text_sha': kotor1.TEXT_SHA, 'no_permission': nucleo.NO_PERMISSION}]))
    elif command == 'synthetic':
        out = args[0]
        write(os.path.join(out, 'dialog.tlk'), synthetic_tlk())
        write(os.path.join(out, 'ucs.pc'), synthetic_ucs())
        write(os.path.join(out, 'ui_common_pc.oppc'), synthetic_oppc())
    elif command == 'build':
        key, source, out = args
        g = GAMES[key]
        originals = {f.name: nucleo.read(os.path.join(source, f.name)) for f in g.files}
        built, message = g.build(originals)
        for name, data in built.items():
            write(os.path.join(out, name), data)
        print(json.dumps(message))
    elif command == 'act':
        # um nome que não é UTF-8 vira '?' na resposta: o JSON daqui não leva os substitutos do Python
        print(json.dumps(act(json.loads(args[0])), ensure_ascii=False).encode('utf-8', 'replace').decode())
    elif command == 'vdf':
        print(json.dumps(deteccao.parse_vdf(args[0])))
    else:
        raise SystemExit(f'comando desconhecido: {command}')


main()
