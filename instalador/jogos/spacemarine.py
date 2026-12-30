"""Warhammer 40,000: Space Marine (2011): troca os textos do ucs.pc e põe o til na fonte do ui_common_pc.oppc."""
import os
import struct
import zlib

from instalador import ROOT, nucleo

TRANSLATION = os.path.join(ROOT, 'spacemarine-ptbr', 'traducao', 'ptbr.tsv')


def build_ucs(original, translation=TRANSLATION):
    """Devolve (ucs.pc traduzido, quantidade de textos traduzidos)."""
    import fonte  # aqui dentro para o KOTOR não depender do Pillow
    raw = zlib.decompress(original[4:])
    assert len(raw) == struct.unpack('<I', original[:4])[0]
    text = raw.decode('utf-16-le')
    bom = text.startswith('\ufeff')
    text = text.lstrip('\ufeff')
    pt = {}
    with open(translation, encoding='utf-8') as fh:
        for line in fh:
            line = line.rstrip('\n')
            if '\t' in line:
                k, v = line.split('\t', 1)
                pt[k] = v
    out, done = [], 0
    for line in text.split('\r\n'):
        if '\t' in line:
            k, en = line.split('\t', 1)
            if k in pt and pt[k].strip():
                lead = en[:len(en) - len(en.lstrip())]
                trail = en[len(en.rstrip()):]
                line = k + '\t' + lead + pt[k].strip().translate(fonte.REMAP) + trail
                done += 1
        out.append(line)
    new = (('\ufeff' if bom else '') + '\r\n'.join(out)).encode('utf-16-le')
    packed = struct.pack('<I', len(new)) + zlib.compress(new, 9)
    assert zlib.decompress(packed[4:]) == new
    return packed, done


def build(originals):
    import fonte
    ucs, done = build_ucs(originals['ucs.pc'])
    return ({'ucs.pc': ucs, 'ui_common_pc.oppc': fonte.build(originals['ui_common_pc.oppc'])},
            f'Tradução instalada: {done} de 10.293 textos em português, fonte com til.\n'
            'Dica: para ver as falas traduzidas, ligue as legendas em Opções > Áudio.')


GAME = nucleo.Game(
    key='spacemarine-ptbr',
    title='Warhammer 40,000: Space Marine (2011)',
    files=(nucleo.GameFile('ucs.pc', 'data/locale/english/ucs.pc',
                           'e0cb0054c43b98556e08d684ccfadafc1596b7396ce83c61336cc8109a8f78cd'),
           nucleo.GameFile('ui_common_pc.oppc', 'data/packages/ui_common_pc.oppc',
                           '5a3ccc491e2c4d70d57cad2a2500a34187796eacede13ec0379429b7eb8747fb')),
    process='SpaceMarine.exe',
    build=build,
    repair='Na Steam: Propriedades > Arquivos instalados > Verificar integridade dos arquivos; depois tente de novo.',
    steam_dir='Warhammer 40,000 Space Marine',
)
