"""Leitura e gravação do dialog.tlk (TLK V3.0) do KOTOR 1/2.

Cada entrada tem flags, som, tamanho de voz e texto (cp1252). Só o texto é trocado na tradução;
todo o resto é gravado como veio. Autoteste: python3 -I tlk.py <dialog.tlk> (ida e volta idêntica).
"""
import struct
import sys

ENTRY = '<I16sIIIIf'  # flags, resref do som, volume, pitch, deslocamento do texto, tamanho, duração da voz


def read(data):
    assert data[:8] == b'TLK V3.0', data[:8]
    lang, count, off = struct.unpack_from('<III', data, 8)
    rows = []
    for i in range(count):
        flags, res, vol, pit, so, size, length = struct.unpack_from(ENTRY, data, 20 + i * 40)
        text = data[off + so: off + so + size].decode('cp1252') if size else ''
        # entrada vazia pode guardar um deslocamento próprio (0 no KOTOR 1): guardado para a ida e volta bater
        rows.append({'flags': flags, 'res': res, 'vol': vol, 'pit': pit, 'len': length,
                     'text': text, 'empty_off': 0 if size else so})
    return lang, rows


def build(lang, rows):
    off = 20 + len(rows) * 40
    head, body, pos = [], [], 0
    for r in rows:
        b = r['text'].encode('cp1252')
        head.append(struct.pack(ENTRY, r['flags'], r['res'], r['vol'], r['pit'],
                                pos if b else r['empty_off'], len(b), r['len']))
        body.append(b)
        pos += len(b)
    return b'TLK V3.0' + struct.pack('<III', lang, len(rows), off) + b''.join(head) + b''.join(body)


if __name__ == '__main__':
    raw = open(sys.argv[1], 'rb').read()
    assert build(*read(raw)) == raw, 'ida e volta diferente do original'
    print(f'ok: {len(read(raw)[1])} entradas, ida e volta idêntica ({len(raw)} bytes)')
