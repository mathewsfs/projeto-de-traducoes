"""Autoteste da janela: xvfb-run -a python3 -I -B instalador/teste_janela.py (precisa de tkinter e Pillow)."""
import os
import sys
import tempfile

try:
    import tkinter
except ImportError:
    if os.environ.get('CI'):
        raise  # na esteira o teste da janela tem que rodar
    print('pulado: este Python não tem tkinter (rode com o comando da docstring)')
    sys.exit(0)

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))
from instalador import __main__ as entry, janela, nucleo  # noqa: E402

ORIG = b'ORIG one'
g = nucleo.Game(key='teste-ptbr', title='Jogo de Teste',
                files=(nucleo.GameFile('texto.dat', 'texto.dat', nucleo.sha(ORIG)),), process='jogo.exe',
                build=lambda o: ({k: v.replace(b'ORIG', b'PTBR') for k, v in o.items()}, 'Tradução instalada: teste.'),
                repair='Repare na loja.')
off = lambda process: False  # noqa: E731

root = tkinter.Tk()
root.withdraw()
with tempfile.TemporaryDirectory(prefix='jogo çã ') as tmp:
    a, data = os.path.join(tmp, 'Jogo A'), os.path.join(tmp, 'dados')
    os.makedirs(a)
    path = os.path.join(a, 'texto.dat')
    open(path, 'wb').write(ORIG)

    w = janela.Window(root, [g], find=lambda game: None, data=data, running=off)
    assert 'Escolha a pasta' in w.status_var.get()
    assert w.signature.cget('text') == 'Um projeto by Fluxora'
    assert w.install_btn.instate(['disabled']) and w.uninstall_btn.instate(['disabled'])

    w.folder_var.set(tmp)  # pasta errada: a de cima
    root.update()
    assert 'não parece ser' in w.status_var.get() and w.install_btn.instate(['disabled'])
    assert str(w.status.cget('highlightbackground')) == janela.ERROR, 'erro com borda, não só com cor de texto'
    assert str(w.install_btn.cget('default')) == 'normal', 'botão desligado não é o padrão'

    w.folder_var.set(f'  "{a}" ')  # colada com aspas e espaços
    root.update()
    assert 'original' in w.status_var.get()
    assert w.install_btn.instate(['!disabled']) and w.uninstall_btn.instate(['disabled'])
    assert 'texto.dat' in w.details_var.get(), 'mostra o que vai trocar antes de instalar'
    assert str(w.status.cget('highlightbackground')) == janela.FACE
    assert str(w.install_btn.cget('default')) == 'active'
    for button in (w.browse_btn, w.install_btn, w.uninstall_btn):
        assert button.bind('<Return>') and button.bind('<KP_Enter>'), 'Enter aciona o botão em foco'
    assert str(w.box.text.cget('takefocus')) == '1', 'o texto entra na ordem do Tab'

    shown = lambda: w.box.text.get('1.0', 'end')  # noqa: E731
    note, copy = os.path.join(data, 'instalado.json'), os.path.join(data, 'original', 'texto.dat')
    for part in (a, os.path.join(data, 'original'), 'Nada é instalado no sistema', 'não acessa a internet',
                 'voltar atrás'):
        assert part in shown(), part

    w.install_btn.invoke()
    root.update()
    assert all(p in shown() for p in (path, copy, note)), 'lista os caminhos completos do que fez'
    assert 'Criado: cópia do original' in shown() and 'Criado: anotação' in shown()
    assert open(path, 'rb').read() == b'PTBR one' and 'Tradução instalada' in w.result_var.get()
    assert 'Tradução instalada' in w.status_var.get() and w.uninstall_btn.instate(['!disabled'])

    w.install_btn.invoke()  # reinstalar: a cópia não é criada de novo e a anotação já existia
    root.update()
    assert copy not in shown() and 'já estava guardada' in shown() and 'Atualizado: anotação' in shown()
    assert 'Criado' not in shown()

    w.running = lambda process: True  # jogo aberto: recusa aparece na janela, sem exceção
    w.uninstall_btn.invoke()
    root.update()
    assert 'Feche o jogo' in w.result_var.get() and open(path, 'rb').read() == b'PTBR one'
    assert w.box.text.tag_ranges('error'), 'a recusa fica marcada'
    assert 'Nenhum arquivo foi criado ou alterado' in shown()
    w.running = off
    w.uninstall_btn.invoke()
    root.update()
    assert open(path, 'rb').read() == ORIG
    assert path in shown() and note not in shown() and 'Nada foi criado nem apagado' in shown()

    # falha depois de guardar a cópia: a janela diz o que ficou gravado
    os.remove(copy)
    os.remove(note)
    real_replace = os.replace

    def broken(src, dst):
        if dst == path:
            raise PermissionError(13, 'em uso')
        real_replace(src, dst)
    os.replace = broken
    try:
        w.install_btn.invoke()
    finally:
        os.replace = real_replace
    root.update()
    assert 'Antes de parar' in shown() and copy in shown() and note in shown() and path not in shown()
    w.folder_var.set(a)  # mexer na pasta volta à explicação
    assert 'O que "Instalar tradução" faz' in shown()

    w2 = janela.Window(tkinter.Toplevel(root), [g], find=lambda game: a, data=data, running=off)
    assert w2.folder_var.get() == a, 'pasta achada já vem preenchida'
root.destroy()

assert entry.self_test() == 0

# E5b: Pillow quebrado no pacote tem que derrubar o autoteste, e não aparecer como "jogo incompatível"
from PIL import Image  # noqa: E402

real_open = Image.open
Image.open = lambda *args, **kwargs: 1 / 0
try:
    assert entry.self_test() == 1
finally:
    Image.open = real_open
print('ok: a janela mostra a situação, liga os botões certos, instala e volta')
