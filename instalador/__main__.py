"""Entrada do instalador: abre a janela; `--autoteste [log]` confere o programa empacotado e sai com 0 ou 1."""
import os
import sys

if not getattr(sys, 'frozen', False):
    sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))


def check_pillow(image):
    """O que fonte.py usa do Pillow, com um DDS de 4x4 inventado: quebrado no pacote, pareceria jogo incompatível."""
    import io
    import struct
    header = (struct.pack('<4s7I44x', b'DDS ', 124, 0x1007, 4, 4, 16, 0, 0)
              + struct.pack('<2I4s5I', 32, 4, b'DXT5', 0, 0, 0, 0, 0) + struct.pack('<5I', 0x1000, 0, 0, 0, 0))
    block = bytes([200, 200]) + bytes(14)  # alfa 200 nos 16 pontos
    alpha = image.open(io.BytesIO(header + block)).split()[3]
    copy = image.new('L', (4, 4), 0)
    copy.paste(alpha.crop((0, 0, 4, 4)), (0, 0))
    assert copy.load()[3, 3] == 200


def self_test(log=None):
    try:
        import tempfile
        import tkinter

        # antes de fonte/smfont/tlk: é o pacote que põe as pastas ferramentas/ no sys.path
        from instalador import janela, nucleo  # noqa: F401  (a janela tem que estar no pacote)
        from instalador.jogos import kotor1, spacemarine
        import fonte
        import smfont  # noqa: F401
        import tlk  # noqa: F401
        check_pillow(fonte.Image)
        for path in (kotor1.TRANSLATION, spacemarine.TRANSLATION):
            assert os.path.getsize(path) > 0, path
        original = b'original'
        game = nucleo.Game(key='autoteste', title='Autoteste', process='nenhum-jogo.exe', repair='',
                           files=(nucleo.GameFile('a.dat', 'a.dat', nucleo.sha(original)),),
                           build=lambda originals: ({'a.dat': b'traduzido'}, 'ok'))
        with tempfile.TemporaryDirectory() as root:
            folder, data = os.path.join(root, 'jogo'), os.path.join(root, 'dados')
            os.makedirs(folder)
            nucleo.write_atomic(os.path.join(folder, 'a.dat'), original)
            nucleo.install(game, folder, data)
            assert nucleo.read(os.path.join(folder, 'a.dat')) == b'traduzido'
            nucleo.uninstall(game, folder, data)
            assert nucleo.read(os.path.join(folder, 'a.dat')) == original
        tkinter.Tk().destroy()
        return 0
    except Exception:
        import traceback
        if log:
            with open(log, 'w', encoding='utf-8') as fh:
                fh.write(traceback.format_exc())
        return 1


if __name__ == '__main__':
    if sys.argv[1:2] == ['--autoteste']:
        sys.exit(self_test(*sys.argv[2:3]))
    from instalador import janela
    janela.main()
