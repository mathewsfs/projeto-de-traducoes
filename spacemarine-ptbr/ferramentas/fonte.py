"""Gera o ui_common_pc.oppc com Ã ã Õ õ na fonte fonts_en (XBourgeoix).

O jogo não tem til na fonte. Os slots Ą ą Ę ę (polonês, inúteis em pt-BR) viram Ã ã Õ õ:
o contorno vetorial (que o jogo usa) passa a ser a letra base + o til do Ñ/ñ, o atlas
fonts_en_F0 ganha as mesmas letras e o avanço passa a ser o da letra base. No texto,
troca-se Ã→Ą, ã→ą, Õ→Ę, õ→ę (ver REMAP). O glifo ≈ (não usado) é esvaziado
para a tag manter o mesmo tamanho; assim nada mais no pacote muda de lugar.
"""
import io
import struct
import zlib

from PIL import Image

from smfont import Font3, TexInfo, bbox, join_tags, parse_glyph, shift, split_tags, write_glyph

REMAP = str.maketrans({'Ã': 'Ą', 'ã': 'ą', 'Õ': 'Ę', 'õ': 'ę'})
GFX_OFF, GFX_LEN = 6786944, 83950
DDS_OFF, DDS_LEN = 3686528 + 1404224, 524416
HEADER = 4100
AW, AH = 1024, 512
S = 1 / 640  # px do atlas por unidade da fonte
DONOR = '≈'
SLOTS = {'Ą': ('A', 'Ñ', 'N'), 'ą': ('a', 'ñ', 'n'), 'Ę': ('O', 'Ñ', 'N'), 'ę': ('o', 'ñ', 'n')}
FREE_ROW = 276  # atlas livre daqui para baixo


def _encode_alpha_block(vals):
    a0, a1 = max(vals), min(vals)
    if a0 == a1:
        if a0 == 0:
            return bytes(8)
        a1 = a0 - 1
    pal = [a0, a1] + [((7 - i) * a0 + i * a1) // 7 for i in range(1, 7)]
    bits = 0
    for i, v in enumerate(vals):
        k = min(range(8), key=lambda j: abs(pal[j] - v))
        bits |= k << (3 * i)
    return bytes([a0, a1]) + bits.to_bytes(6, 'little')


def _px_cell(g):
    return g[0] * AW, g[1] * AH, g[2] * AW, g[3] * AH, g[4] * AW, g[5] * AH


def build(original: bytes) -> bytes:
    assert original[:4] == b'OBPK', 'não é um pacote OBPK'
    do = zlib.decompressobj()
    blob = do.decompress(original[HEADER:])
    assert not do.unused_data and len(blob) == struct.unpack('<I', original[HEADER - 4:HEADER])[0]
    gfx = blob[GFX_OFF:GFX_OFF + GFX_LEN]
    dds = bytearray(blob[DDS_OFF:DDS_OFF + DDS_LEN])
    assert gfx[:3] == b'GFX' and dds[:4] == b'DDS ', 'layout do pacote diferente do esperado'

    head, tags = split_tags(gfx)
    font_tags = {Font3(t).fid: i for i, (c, t, _) in enumerate(tags) if c == 75}
    tex_i = [i for i, (c, _, _) in enumerate(tags) if c == 1002][0]
    ti = TexInfo(tags[tex_i][1])
    alpha = Image.open(io.BytesIO(bytes(dds))).split()[3]
    new_alpha = alpha.copy()

    cursor_x, cell_y = 4, 280
    for fid, tag_idx in sorted(font_tags.items()):
        f = Font3(tags[tag_idx][1])
        tmap = dict((a, b) for a, b in [x for x in ti.fonts if x[0] == fid][0][1])
        for slot, (base_ch, src_ch, plain_ch) in SLOTS.items():
            bi, si, pi, slot_i = f.index(base_ch), f.index(src_ch), f.index(plain_ch), f.index(slot)
            bl, bt, br, bb, box, boy = _px_cell(ti.glyphs[tmap[bi]])
            sl, st, sr, sb, sox, soy = _px_cell(ti.glyphs[tmap[si]])
            bl, bt, br, bb, sl, st, sr, sb = map(round, (bl, bt, br, bb, sl, st, sr, sb))

            tilde = min(parse_glyph(f.shapes[si]), key=lambda c: bbox([c])[1])
            t_box = bbox([tilde])
            plain_box = bbox(parse_glyph(f.shapes[pi]))
            base_box = bbox(parse_glyph(f.shapes[bi]))
            assert t_box[3] < plain_box[1]
            dx_units = (base_box[0] + base_box[2]) / 2 - (plain_box[0] + plain_box[2]) / 2
            dy_units = min(0, base_box[1] - plain_box[1])

            # atlas
            cut_row = round(soy + (t_box[3] + plain_box[1]) / 2 * S)
            tilde_img = alpha.crop((sl, st, sr, cut_row))
            base_img = alpha.crop((bl, bt, br, bb))
            bw, bh = br - bl, bb - bt
            tx0 = round((sl - sox) + dx_units * S + (box - bl))
            ty0 = round((st - soy) + dy_units * S + (boy - bt))
            x0, y0 = min(0, tx0), min(0, ty0)
            cw, ch = max(bw, tx0 + tilde_img.width) - x0, bh - y0
            base_l = Image.new('L', (cw, ch), 0)
            base_l.paste(base_img, (-x0, -y0))
            tilde_l = Image.new('L', (cw, ch), 0)
            tilde_l.paste(tilde_img, (tx0 - x0, ty0 - y0))
            merged = Image.new('L', (cw, ch), 0)
            mp, bp, tp = merged.load(), base_l.load(), tilde_l.load()
            for yy in range(ch):
                for xx in range(cw):
                    mp[xx, yy] = max(bp[xx, yy], tp[xx, yy])
            ax = cursor_x
            new_alpha.paste(merged, (ax, cell_y))
            ox = ax + (box - bl) - x0
            oy = cell_y + (boy - bt) - y0
            ti.glyphs[tmap[slot_i]] = [ax / AW, cell_y / AH, (ax + cw) / AW, (cell_y + ch) / AH, ox / AW, oy / AH]
            cursor_x = ax + cw + 8
            cursor_x += -cursor_x % 4

            # vetor + avanço
            composite = parse_glyph(f.shapes[bi]) + shift([tilde], round(dx_units), round(dy_units))
            shape = write_glyph(composite)
            assert parse_glyph(shape) == composite
            f.shapes[slot_i] = shape
            f.advances[slot_i] = f.advances[bi]

        donor = f.index(DONOR)
        f.shapes[donor] = b'\x10\x00'
        slack = len(tags[tag_idx][1]) - len(f.build())
        assert slack >= 0, 'glifo doador pequeno demais'
        f.shapes[donor] += bytes(slack)
        new_t = f.build()
        assert len(new_t) == len(tags[tag_idx][1])
        tags[tag_idx][1] = new_t

    new_ti = ti.build()
    assert len(new_ti) == len(tags[tex_i][1])
    tags[tex_i][1] = new_ti
    new_gfx = join_tags(head, tags)
    assert len(new_gfx) == GFX_LEN

    na, oa = new_alpha.load(), alpha.load()
    for by in range(AH // 4):
        for bx in range(AW // 4):
            vals = [na[bx * 4 + i % 4, by * 4 + i // 4] for i in range(16)]
            if vals != [oa[bx * 4 + i % 4, by * 4 + i // 4] for i in range(16)]:
                assert by * 4 >= FREE_ROW, 'mexeria em área ocupada do atlas'
                o = 128 + (by * (AW // 4) + bx) * 16
                dds[o:o + 8] = _encode_alpha_block(vals)

    new_blob = bytearray(blob)
    new_blob[GFX_OFF:GFX_OFF + GFX_LEN] = new_gfx
    new_blob[DDS_OFF:DDS_OFF + DDS_LEN] = dds
    assert len(new_blob) == len(blob)
    out = original[:HEADER] + zlib.compress(bytes(new_blob), 9)
    assert zlib.decompress(out[HEADER:]) == bytes(new_blob)
    return out
