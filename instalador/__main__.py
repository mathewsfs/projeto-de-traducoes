"""Entrada do instalador: abre a janela; `--autoteste [log]` confere o programa empacotado e sai com 0 ou 1."""
import os
import sys

if not getattr(sys, 'frozen', False):
    sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))


def self_test(log=None):
    try:
        import tempfile
        import tkinter

        # antes de fonte/smfont/tlk: é o pacote que põe as pastas ferramentas/ no sys.path
        from instalador import janela, nucleo  # noqa: F401  (a janela tem que estar no pacote)
        from instalador.jogos import kotor1, spacemarine
        import fonte  # noqa: F401  (traz o Pillow)
        import smfont  # noqa: F401
        import tlk  # noqa: F401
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
