"""De ponta a ponta numa tela X11 (virtual): teclado, mouse, área de transferência e acento de tecla morta.
Uso, com DISPLAY apontando para a tela: python3 -I -B tela.py <binário jogo_falso> [pasta das capturas]"""
import ctypes
import os
import shutil
import subprocess
import sys
import tempfile
import time

EXE = os.path.abspath(sys.argv[1])
SHOTS = sys.argv[2] if len(sys.argv) > 2 else None
x11, xtst = ctypes.CDLL('libX11.so.6'), ctypes.CDLL('libXtst.so.6')
x11.XOpenDisplay.restype = ctypes.c_void_p
x11.XStringToKeysym.restype = ctypes.c_ulong
x11.XInternAtom.restype = ctypes.c_ulong
x11.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
display = ctypes.c_void_p(x11.XOpenDisplay(None))


def sync(wait=0.15):
    x11.XSync(display, 0)
    time.sleep(wait)


def xdo(*args):
    return subprocess.run(['xdotool', *args], capture_output=True, text=True).stdout


def key(*keys):
    xdo('key', '--clearmodifiers', *keys)
    sync()


def press(code):
    for down in (1, 0):
        xtst.XTestFakeKeyEvent(display, code, down, 0)
        sync()


def dead_acute_e():
    """Acento agudo por tecla morta e um "e". A tecla é posta no mapa por nós mesmos: o xdotool antigo (o do
    Ubuntu 22.04) se perde ao emprestar uma tecla para um símbolo que o teclado não tem."""
    spare = 0
    low, high = ctypes.c_int(), ctypes.c_int()
    x11.XDisplayKeycodes(display, ctypes.byref(low), ctypes.byref(high))
    x11.XGetKeyboardMapping.restype = ctypes.POINTER(ctypes.c_ulong)
    for code in range(high.value, low.value, -1):
        per = ctypes.c_int()
        symbols = x11.XGetKeyboardMapping(display, code, 1, ctypes.byref(per))
        empty = not any(symbols[i] for i in range(per.value))
        x11.XFree(symbols)
        if empty:
            spare = code
            break
    assert spare, 'não há tecla livre no mapa para a tecla morta'
    acute = x11.XStringToKeysym(b'dead_acute')
    x11.XChangeKeyboardMapping(display, spare, 2, (ctypes.c_ulong * 2)(acute, acute), 1)
    sync(1)  # a janela relê o mapa
    press(spare)
    press(x11.XKeysymToKeycode(display, x11.XStringToKeysym(b'e')))


def click(x, y, button=1):
    xtst.XTestFakeMotionEvent(display, -1, int(x), int(y), 0)
    sync()
    for down in (1, 0):
        xtst.XTestFakeButtonEvent(display, button, down, 0)
        sync()


def window_id():
    for _ in range(50):
        found = xdo('search', '--onlyvisible', '--name', 'pt-BR').split()
        if found:
            return int(found[0])
        time.sleep(0.2)
    raise AssertionError('a janela não apareceu')


def geometry():
    out = xdo('getwindowgeometry', '--shell', str(window_id()))
    values = dict(line.split('=') for line in out.split() if '=' in line)
    return tuple(int(values[k]) for k in ('X', 'Y', 'WIDTH', 'HEIGHT'))


def shot(name):
    if SHOTS:
        from PIL import ImageGrab
        time.sleep(0.4)
        x, y, w, h = geometry()
        ImageGrab.grab().crop((x, y, x + w, y + h)).save(os.path.join(SHOTS, name + '.png'))


def clipboard():
    code = 'import tkinter; r = tkinter.Tk(); r.withdraw(); print(r.clipboard_get(), end="")'
    return subprocess.run([sys.executable, '-I', '-c', code], capture_output=True, text=True, timeout=5).stdout


def close():
    """O pedido de fechar que o gerenciador de janelas mandaria."""
    class Message(ctypes.Structure):
        _fields_ = [('type', ctypes.c_int), ('serial', ctypes.c_ulong), ('send_event', ctypes.c_int),
                    ('display', ctypes.c_void_p), ('window', ctypes.c_ulong), ('message_type', ctypes.c_ulong),
                    ('format', ctypes.c_int), ('data', ctypes.c_long * 5), ('pad', ctypes.c_long * 12)]
    atom = lambda name: x11.XInternAtom(display, name, 0)
    event = Message(33, 0, 1, display, window_id(), atom(b'WM_PROTOCOLS'), 32)
    event.data[0] = atom(b'WM_DELETE_WINDOW')
    x11.XSendEvent(display, ctypes.c_ulong(event.window), 0, 0, ctypes.byref(event))
    sync()


def until(what, check, seconds=5):
    end = time.time() + seconds
    while time.time() < end:
        if check():
            print('ok:', what)
            return
        time.sleep(0.1)
    shot('falha')
    print('FALHOU:', what, flush=True)
    raise AssertionError(what)


home = tempfile.mkdtemp(prefix='tela-')
env = dict(os.environ, LC_ALL='pt_BR.UTF-8')
env.pop('WAYLAND_DISPLAY', None)
window = subprocess.Popen([EXE, home, 'spacemarine'], env=env)
try:
    game = os.path.join(home, '.steam/steam/steamapps/common/Warhammer 40,000 Space Marine')
    text = os.path.join(game, 'data/locale/english/ucs.pc')
    translated = lambda: open(text, 'rb').read() == b'PTBR ucs.pc'
    original = lambda: open(text, 'rb').read() == b'ORIG ucs.pc'
    xdo('windowfocus', str(window_id()))
    time.sleep(1)
    assert original(), 'o jogo falso não começou original'

    key('Return')  # o foco começa em "Instalar tradução"
    until('Enter instala', translated)
    key('Tab', 'space')
    until('Tab e Espaço voltam ao original', original)
    shot('foco-botao')

    def buttons():
        x, y, w, h = geometry()
        return (x + w - 279, y + h - 31), (x + w - 100, y + h - 31)

    click(*buttons()[0])
    until('clique instala', translated)
    click(*buttons()[1])
    until('clique volta ao original', original)

    x, y, w, h = geometry()
    entry = (x + 300, y + 123)
    click(*entry)
    key('ctrl+a', 'ctrl+c')
    until('Ctrl+C no campo', lambda: clipboard() == game)
    key('BackSpace')
    shot('campo-vazio')
    key('ctrl+v')
    until('Ctrl+V de volta', lambda: (click(*buttons()[0]), translated())[1])
    click(*buttons()[1])
    until('voltou', original)

    # pasta com acento, digitada com tecla morta
    accented = os.path.join(home, 'é')
    shutil.copytree(game, accented)
    click(*entry)
    key('ctrl+a')
    xdo('type', home + '/')
    dead_acute_e()
    shot('acento')
    other = os.path.join(accented, 'data/locale/english/ucs.pc')
    click(*buttons()[0])
    until('tecla morta escreve o acento', lambda: open(other, 'rb').read() == b'PTBR ucs.pc')
    assert original(), 'a pasta com acento não podia mexer na de origem'

    # lista de jogos pelo teclado, e Esc fecha só ela
    click(x + 300, y + 53)
    shot('lista')
    key('Escape')
    assert window.poll() is None, 'Esc na lista fechou o programa'

    # caixa de texto: clique duplo, Ctrl+A e menu do botão direito
    x, y, w, h = geometry()
    click(x + 100, y + 260)
    key('ctrl+a', 'ctrl+c')
    until('copiar o texto da caixa', lambda: accented in clipboard())
    click(x + 300, y + 260, button=3)
    shot('menu')
    key('Escape')

    # menor que o pedido (ladrilhos): não cai, e dá para usar pelo teclado
    for width, height in ((640, 615), (100, 100), (400, 360)):
        xdo('windowsize', str(window_id()), str(width), str(height))
        sync(1)
        assert window.poll() is None, f'caiu com a janela em {width}x{height}'
    x, y, w, h = geometry()
    before = open(other, 'rb').read()
    for _ in range(12):  # até o foco cair num botão de instalar ou voltar, ligado
        key('Tab')
        key('Return')
        time.sleep(0.5)
        if open(other, 'rb').read() != before:
            break
    until('instala ou volta numa janela pequena', lambda: open(other, 'rb').read() != before)
    shot('janela-pequena')

    close()
    until('fechar encerra com sucesso', lambda: window.poll() == 0)
finally:
    window.kill()
    window.wait()
    shutil.rmtree(home, ignore_errors=True)

# sem sessão gráfica: mensagem clara e saída com erro
blind = {k: v for k, v in os.environ.items() if k not in ('DISPLAY', 'WAYLAND_DISPLAY')}
home = tempfile.mkdtemp(prefix='tela-')
result = subprocess.run([EXE, home], env=blind, capture_output=True, text=True, timeout=10)
shutil.rmtree(home, ignore_errors=True)
assert result.returncode != 0 and 'Não consegui abrir a janela' in result.stderr, result
print('ok: sem tela, mensagem no terminal')
