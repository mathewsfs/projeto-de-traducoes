"""Autoteste do nucleo.py: python3 -I -B instalador/teste_nucleo.py"""
import dataclasses
import os
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))
from instalador import nucleo  # noqa: E402

ORIG_A, ORIG_B = b'ORIG one', b'ORIG two'  # B = cópia de outra loja: aceita por accepts, bytes diferentes
off = lambda process: False  # noqa: E731


def build(originals):
    return {k: v.replace(b'ORIG', b'PTBR') for k, v in originals.items()}, 'Tradução instalada: teste.'


def game(files=(('texto.dat', 'Dados/texto.dat'),)):
    return nucleo.Game(key='teste-ptbr', title='Jogo de Teste',
                       files=tuple(nucleo.GameFile(n, r, nucleo.sha(ORIG_A)) for n, r in files),
                       process='jogo.exe', build=build, repair='Repare na loja.',
                       accepts=lambda name, data: data.startswith(b'ORIG'))


def folder(root, name, content=ORIG_A, rels=('Dados/texto.dat',)):
    d = os.path.join(root, name)
    for rel in rels:
        path = os.path.join(d, *rel.split('/'))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, 'wb').write(content)
    return d


def refused(fn, *args, **kwargs):
    try:
        fn(*args, **kwargs)
    except nucleo.InstallError as exc:
        return str(exc)
    return None


def state(g, d, data):
    st = nucleo.status(g, d, data)
    return st.code, st.can_install, st.can_uninstall


with tempfile.TemporaryDirectory(prefix='jogo çã ') as root:  # acento e espaço no caminho
    data, g = os.path.join(root, 'dados'), game()
    a = folder(root, 'Jogo A')
    path = os.path.join(a, 'Dados', 'texto.dat')

    # situações sem jogo
    assert state(g, '', data) == ('sem_pasta', False, False)
    st = nucleo.status(g, root, data)  # pasta errada: a de cima
    assert st.code == 'nao_e_o_jogo' and 'Dados/texto.dat' in st.message and not st.can_install

    # ida e volta
    assert state(g, a, data) == ('original', True, False)
    assert nucleo.install(g, a, data, running=off) == 'Tradução instalada: teste.'
    assert nucleo.read(path) == b'PTBR one'
    assert nucleo.read(os.path.join(data, 'original', 'texto.dat')) == ORIG_A
    assert state(g, a, data) == ('traduzido', True, True)
    nucleo.install(g, a, data, running=off)  # reinstalar por cima
    assert nucleo.uninstall(g, a, data, running=off) == 'Jogo de volta ao original (inglês).'
    assert nucleo.read(path) == ORIG_A and state(g, a, data) == ('original', True, False)
    assert refused(nucleo.uninstall, g, a, data, running=off) == 'Não há tradução instalada nesta pasta.'

    # instalado.json antigo (só a chave do arquivo) continua valendo
    old = os.path.join(root, 'dados-antigos')
    os.makedirs(os.path.join(old, 'original'))
    open(os.path.join(old, 'original', 'texto.dat'), 'wb').write(ORIG_A)
    open(os.path.join(old, 'instalado.json'), 'w').write('{"texto.dat": "%s"}' % nucleo.sha(b'PTBR one'))
    o = folder(root, 'Jogo Antigo', b'PTBR one')
    assert state(g, o, old) == ('traduzido', True, True)
    nucleo.uninstall(g, o, old, running=off)
    assert nucleo.read(os.path.join(o, 'Dados', 'texto.dat')) == ORIG_A

    # outra loja: mesmo texto, bytes diferentes; cada pasta volta aos seus bytes
    b = folder(root, 'Jogo B', ORIG_B)
    assert state(g, b, data) == ('outra_loja', True, False)
    nucleo.install(g, a, data, running=off)
    nucleo.install(g, b, data, running=off)
    nucleo.uninstall(g, a, data, running=off)
    nucleo.uninstall(g, b, data, running=off)
    assert nucleo.read(path) == ORIG_A and nucleo.read(os.path.join(b, 'Dados', 'texto.dat')) == ORIG_B

    # desconhecido (inclusive a nossa tradução sem anotação): recusa, não toca, botões desligados
    c, empty = folder(root, 'Jogo C', b'PTBR one'), os.path.join(root, 'dados-vazios')
    assert state(g, c, empty) == ('desconhecido', False, False)
    assert not os.path.exists(empty), 'olhar a situação não pode gravar nada'
    msg = refused(nucleo.install, g, c, empty, running=off)
    assert msg and nucleo.sha(b'PTBR one')[:12] in msg and 'Repare na loja.' in msg
    assert refused(nucleo.uninstall, g, c, empty, running=off)
    assert nucleo.read(os.path.join(c, 'Dados', 'texto.dat')) == b'PTBR one'

    # jogo aberto
    assert refused(nucleo.install, g, a, data, running=lambda p: True) == 'Feche o jogo antes de continuar.'

    # cópia guardada alterada: não volta por cima de nada
    nucleo.install(g, a, data, running=off)
    backup = os.path.join(data, 'original', 'texto.dat')
    open(backup, 'wb').write(b'estragada')
    assert 'sumiu ou foi alterada' in refused(nucleo.uninstall, g, a, data, running=off)
    assert nucleo.read(path) == b'PTBR one'
    open(backup, 'wb').write(ORIG_A)
    nucleo.uninstall(g, a, data, running=off)

    # instalado.json quebrado vale como vazio
    open(os.path.join(data, 'instalado.json'), 'w').write('{quebrado')
    assert state(g, a, data) == ('original', True, False)

    # nome com maiúsculas diferentes
    d = folder(root, 'Jogo D', rels=('DADOS/Texto.DAT',))
    found = nucleo.find_file(d, 'Dados/texto.dat')
    assert found and os.path.normcase(found) == os.path.normcase(os.path.join(d, 'DADOS', 'Texto.DAT'))
    assert nucleo.find_file(d, 'Dados/nada.dat') is None

    # montagem que falha vira recusa e nada é gravado
    bad = dataclasses.replace(g, build=lambda originals: 1 / 0)
    assert 'não é compatível' in refused(nucleo.install, bad, a, data, running=off)
    assert nucleo.read(path) == ORIG_A

    # dois arquivos: instalação pela metade é reconhecida e tem saída pelos dois botões
    two = game(files=(('um.dat', 'um.dat'), ('dois.dat', 'travada/dois.dat')))
    e = folder(root, 'Jogo E', rels=('um.dat', 'travada/dois.dat'))
    nucleo.install(two, e, data, running=off)
    open(os.path.join(e, 'um.dat'), 'wb').write(ORIG_A)
    assert state(two, e, data) == ('parcial', True, True)
    nucleo.uninstall(two, e, data, running=off)
    assert state(two, e, data) == ('original', True, False)

    # dois arquivos, o segundo em pasta sem escrita: nada é trocado e não sobra temporário
    if os.name != 'nt':
        os.chmod(os.path.join(e, 'travada'), 0o555)
        msg = refused(nucleo.install, two, e, data, running=off)
        os.chmod(os.path.join(e, 'travada'), 0o755)
        assert msg and 'Sem permissão' in msg
        assert nucleo.read(os.path.join(e, 'um.dat')) == ORIG_A
        assert not [f for _, _, files in os.walk(e) for f in files if f.endswith('.ptbr-tmp')]

    # a troca do segundo arquivo falha depois da do primeiro: o primeiro volta ao que era
    real_replace, dest = os.replace, os.path.join(e, 'travada', 'dois.dat')

    def broken_replace(src, dst):
        if dst == dest:
            raise PermissionError(13, 'em uso')
        real_replace(src, dst)
    os.replace = broken_replace
    try:
        assert 'Sem permissão' in refused(nucleo.install, two, e, data, running=off)
    finally:
        os.replace = real_replace
    assert state(two, e, data) == ('original', True, False), 'nenhum arquivo pode ficar trocado'
    assert not [f for _, _, files in os.walk(e) for f in files if f.endswith('.ptbr-tmp')]

    # a nossa tradução com a anotação perdida, mas com a cópia guardada: instalar de novo reconhece e anota
    nucleo.install(g, a, data, running=off)
    os.remove(os.path.join(data, 'instalado.json'))
    assert state(g, a, data)[0] == 'desconhecido'
    nucleo.install(g, a, data, running=off)
    assert state(g, a, data) == ('traduzido', True, True)
    nucleo.uninstall(g, a, data, running=off)

    # antes do clique: arquivo, pasta, cópia, sem instalar nada, sem internet, com volta
    text = nucleo.describe(two, e, data)
    for part in ('um.dat', 'dois.dat', os.path.join(e, 'travada'), os.path.join(data, 'original'),
                 'Nada é instalado no sistema', 'não acessa a internet', 'voltar atrás'):
        assert part in text, part
    assert os.path.join('pasta do jogo, em Dados') in nucleo.describe(g, '', data), 'sem pasta: diz onde fica'

    # a lista do que foi feito é o que mudou no disco (inclusive regravação com o mesmo conteúdo)
    home = os.path.join(root, 'conta')
    data, h = os.path.join(home, 'dados'), folder(home, 'Jogo H', rels=('um.dat', 'travada/dois.dat'))
    um, dois = os.path.join(h, 'um.dat'), os.path.join(h, 'travada', 'dois.dat')
    note = os.path.join(data, 'instalado.json')
    copies = [os.path.join(data, 'original', n) for n in ('um.dat', 'dois.dat')]

    def snapshot():
        return {p: (os.stat(p).st_ino, os.stat(p).st_mtime_ns, nucleo.read(p))
                for d, _, names in os.walk(home) for p in (os.path.join(d, n) for n in names)}

    def run(action, **kwargs):
        """(lista, gravados no disco, criados no disco)"""
        done, before = [], snapshot()
        action(two, h, data, running=off, done=done, **kwargs)
        after = snapshot()
        assert not set(before) - set(after), 'nada é apagado'
        assert len({c.path for c in done}) == len(done)
        assert {c.path for c in done} == {p for p in after if after[p] != before.get(p)}
        assert {c.path for c in done if c.kind == 'criado'} == set(after) - set(before)
        return {(c.kind, c.role, c.path) for c in done}

    assert run(nucleo.install) == {('trocado', 'jogo', um), ('trocado', 'jogo', dois), ('criado', 'anotacao', note),
                                   *(('criado', 'copia', c) for c in copies)}
    assert run(nucleo.install) == {('regravado', 'jogo', um), ('regravado', 'jogo', dois),
                                   ('atualizado', 'anotacao', note)}, 'reinstalar não cria a cópia de novo'
    assert run(nucleo.uninstall) == {('trocado', 'jogo', um), ('trocado', 'jogo', dois)}

    # falha no meio: a lista traz só o que ficou gravado
    def broken_run(fails):
        """Instala do zero com os.replace falhando conforme `fails(destino, vez)`; confere a lista com o disco."""
        shutil.rmtree(data, ignore_errors=True)
        done, before, seen = [], snapshot(), []

        def broken(src, dst):
            seen.append(dst)
            if fails(dst, seen.count(dst)):
                raise PermissionError(13, 'em uso')
            real_replace(src, dst)
        os.replace = broken
        try:
            assert refused(nucleo.install, two, h, data, running=off, done=done)
        finally:
            os.replace = real_replace
        after = snapshot()
        changed = {p for p in after if p not in before or after[p][2] != before[p][2]}
        assert {c.path for c in done} == changed, (done, changed)
        assert not [p for p in after if p.endswith('.ptbr-tmp')]
        return changed

    assert broken_run(lambda dst, n: dst == copies[1]) == {copies[0]}, 'parou na segunda cópia'
    assert broken_run(lambda dst, n: dst == note) == set(copies), 'parou na anotação'
    assert broken_run(lambda dst, n: dst == dois) == {*copies, note}, 'troca recusada: o jogo voltou ao que era'
    stuck = broken_run(lambda dst, n: dst == dois or (dst == um and n > 1))
    assert stuck == {*copies, note, um}, 'não deu para devolver o primeiro: a lista tem que dizer'
    nucleo.uninstall(two, h, data, running=off)

def fresh(name, content=ORIG_A, rels=('Dados/texto.dat',)):
    base = os.path.join(root, name)
    return folder(base, 'jogo', content, rels), os.path.join(base, 'dados'), os.path.join(base, 'jogo', 'Dados', 'texto.dat')


with tempfile.TemporaryDirectory(prefix='revisão ') as root:
    # E1: duas cópias com o mesmo texto e bytes diferentes geram a mesma tradução; cada uma volta aos seus bytes
    same = dataclasses.replace(game(), build=lambda o: ({'texto.dat': b'PTBR igual'}, 'ok'))
    a, data, pa = fresh('A')
    b, _, pb = fresh('B', ORIG_B)
    nucleo.install(same, a, data, running=off)
    nucleo.install(same, b, data, running=off)
    nucleo.install(same, a, data, running=off)  # reinstalar não pode trocar a origem de ninguém
    nucleo.uninstall(same, a, data, running=off)
    nucleo.uninstall(same, b, data, running=off)
    assert (nucleo.read(pa), nucleo.read(pb)) == (ORIG_A, ORIG_B), 'cada cópia volta ao seu original'
    nucleo.install(same, b, data, running=off)  # pasta movida: empate, vale o primeiro original anotado (o de A)
    moved = os.path.join(root, 'B', 'movida')
    os.rename(b, moved)
    nucleo.uninstall(same, moved, data, running=off)
    assert nucleo.read(os.path.join(moved, 'Dados', 'texto.dat')) == ORIG_A

    # anotação antiga (sem "pastas", com ou sem "origens"): instalar em B não muda para onde A volta
    done = nucleo.sha(b'PTBR igual')
    olds = ('{"texto.dat": "%s"}' % done,
            '{"texto.dat": "%s", "origens": {"%s": "%s"}}' % (done, done, nucleo.sha(ORIG_A)))
    for number, old in enumerate(olds):
        for again in (False, True):  # com e sem reinstalar A depois de B
            case = f'antiga{number}{again}'
            a, data, pa = fresh(case + 'A', b'PTBR igual')
            b, _, pb = fresh(case + 'B', ORIG_B)
            os.makedirs(os.path.join(data, 'original'))
            open(os.path.join(data, 'original', 'texto.dat'), 'wb').write(ORIG_A)
            open(os.path.join(data, 'instalado.json'), 'w').write(old)
            nucleo.install(same, b, data, running=off)
            if again:
                nucleo.install(same, a, data, running=off)
            nucleo.uninstall(same, a, data, running=off)
            nucleo.uninstall(same, b, data, running=off)
            assert (nucleo.read(pa), nucleo.read(pb)) == (ORIG_A, ORIG_B), (old, again)

    # E6/F4: anotação válida como JSON mas com tipo errado, ou funda demais, vale como vazia
    for number, bad in enumerate(('{"texto.dat": [1]}', '{"origens": {"a": [1]}}', '{"pastas": [1]}',
                                  '{"pastas": {"x": [1]}}', '[' * 100000 + ']' * 100000)):
        g = game()
        d, data, path = fresh(f'json{number}')
        os.makedirs(data)
        open(os.path.join(data, 'instalado.json'), 'w').write(bad)
        assert state(g, d, data) == ('original', True, False), bad[:30]
        nucleo.install(g, d, data, running=off)
        assert state(g, d, data) == ('traduzido', True, True)

    # E7: a cópia vai para o disco (fsync) e é relida antes de o jogo ser tocado
    g = game()
    d, data, path = fresh('sync')
    events, real_fsync, real_replace = [], os.fsync, os.replace
    os.fsync = lambda fd: (events.append('fsync'), real_fsync(fd))
    os.replace = lambda src, dst: (events.append(dst), real_replace(src, dst))
    try:
        nucleo.install(g, d, data, running=off)
    finally:
        os.fsync, os.replace = real_fsync, real_replace
    assert events[0] == 'fsync' and events.index(path) > 0
    d, data, path = fresh('estraga')
    copy = os.path.join(data, 'original', 'texto.dat')

    def spoil(src, dst):
        real_replace(src, dst)
        if dst == copy:
            open(dst, 'wb').write(b'disco ruim')
    os.replace = spoil
    try:
        msg = refused(nucleo.install, g, d, data, running=off)
    finally:
        os.replace = real_replace
    assert msg and 'não confere' in msg and nucleo.read(path) == ORIG_A, 'cópia ruim: o jogo não é tocado'

    if os.name != 'nt':
        # E8: o modo do arquivo trocado é mantido
        d, data, path = fresh('modo')
        os.chmod(path, 0o664)
        nucleo.install(g, d, data, running=off)
        assert os.stat(path).st_mode & 0o777 == 0o664
        # F3: um link plantado no nome do temporário não faz gravar fora
        d, data, path = fresh('link')
        outside = os.path.join(root, 'de-fora')
        open(outside, 'wb').write(b'intocado')
        os.symlink(outside, path + '.ptbr-tmp')
        nucleo.install(g, d, data, running=off)
        assert nucleo.read(outside) == b'intocado' and nucleo.read(path) == b'PTBR one'
        assert not os.path.islink(path)

    # E3: recusa por permissão sugere primeiro o que é simples; administrador por último
    text = nucleo.NO_PERMISSION
    order = [text.index(part) for part in ('Feche o jogo', 'antivírus', 'somente leitura', 'administrador')]
    assert order == sorted(order), text

# E5a: a busca pelo jogo aberto acha um processo que existe (o próprio Python) e não herda a entrada
assert nucleo.game_running(os.path.basename(sys.executable))
assert not nucleo.game_running('nao-existe-7f3a.exe')
calls, real_run, real_name = [], subprocess.run, os.name


def spy(args, **kwargs):
    calls.append((args, kwargs))
    return subprocess.CompletedProcess(args, 1, stdout=b'')


subprocess.run = spy
had_flag = hasattr(subprocess, 'CREATE_NO_WINDOW')
if not had_flag:
    subprocess.CREATE_NO_WINDOW = 0
root_var = os.environ.pop('SystemRoot', None)
try:
    nucleo.game_running('jogo.exe')
    os.name = 'nt'
    nucleo.game_running('jogo.exe')  # sem SystemRoot
    os.environ['SystemRoot'] = r'D:\Win'
    nucleo.game_running('jogo.exe')
finally:
    subprocess.run, os.name = real_run, real_name
    os.environ.pop('SystemRoot', None)
    if root_var is not None:
        os.environ['SystemRoot'] = root_var
    if not had_flag:
        del subprocess.CREATE_NO_WINDOW
assert all(kwargs.get('stdin') == subprocess.DEVNULL for _, kwargs in calls)
# F1: o tasklist é o do Windows, nunca um solto na pasta do programa
assert [args[0] for args, _ in calls[1:]] == [os.path.join(base, 'System32', 'tasklist.exe')
                                              for base in (r'C:\Windows', r'D:\Win')]

print('ok: nucleo.py instala, volta, recusa o desconhecido e não deixa nada pela metade')
