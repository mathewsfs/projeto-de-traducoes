"""Regras de arquivo das traduções: situação da pasta, instalar e voltar ao original.

Valem para a janela e para os comandos de terminal. Nada é gravado no jogo antes de existir uma cópia conferida do
original, e arquivo desconhecido nunca é sobrescrito. Cópias são achadas pelo conteúdo (SHA-256). A anotação guarda,
por pasta do jogo, de qual original veio cada tradução, para duas cópias do mesmo jogo no computador voltarem cada uma
ao seu; numa pasta sem anotação (movida, ou anotada por versão antiga) vale o conteúdo.
"""
import hashlib
import json
import os
import re
import stat
import subprocess
from collections.abc import Callable
from dataclasses import dataclass

ORIGINS = 'origens'  # no instalado.json: sha da tradução gravada -> sha do original de onde ela veio
FOLDERS = 'pastas'   # no instalado.json: pasta do jogo -> {sha da tradução: sha do original}
NO_PERMISSION = ('Sem permissão para gravar na pasta do jogo. Feche o jogo e tente de novo. Se não resolver, espere o '
                 'antivírus terminar e confira se os arquivos do jogo não estão como "somente leitura" (no Linux, a '
                 'permissão da pasta). Só depois, no Windows, feche este programa, clique nele com o botão direito e '
                 'escolha "Executar como administrador".')


class InstallError(Exception):
    """Recusa com a mensagem pronta para mostrar à pessoa."""


@dataclass(frozen=True)
class GameFile:
    name: str  # chave no instalado.json e nome da cópia
    rel: str   # caminho dentro do jogo, com /
    sha: str   # SHA-256 do original conhecido


@dataclass(frozen=True)
class Game:
    key: str
    title: str
    files: tuple
    process: str
    build: Callable  # {nome: original} -> ({nome: traduzido}, mensagem)
    repair: str      # como reparar os arquivos na loja
    steam_dir: str = ''
    other_dirs: tuple = ()
    markers: tuple = ()               # outros arquivos que provam que a pasta é a do jogo
    accepts: Callable | None = None   # (nome, dados) -> é um original de outra loja?


@dataclass(frozen=True)
class Change:
    """Um arquivo que ficou gravado no disco durante uma instalação ou uma volta."""
    kind: str  # trocado, regravado (mesmo conteúdo), criado, atualizado
    role: str  # jogo, copia, anotacao
    path: str


CHANGE_LABELS = {
    ('trocado', 'jogo'): 'Arquivos do jogo trocados',
    ('regravado', 'jogo'): 'Arquivos do jogo gravados de novo (conteúdo igual ao de antes)',
    ('criado', 'copia'): 'Criado: cópia do original',
    ('atualizado', 'copia'): 'Refeita: cópia do original',
    ('criado', 'anotacao'): 'Criado: anotação do que foi instalado',
    ('atualizado', 'anotacao'): 'Atualizado: anotação do que foi instalado (já existia)',
}


@dataclass(frozen=True)
class Status:
    code: str
    message: str
    can_install: bool = False
    can_uninstall: bool = False


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    with open(path, 'rb') as fh:
        return fh.read()


def write_tmp(path, data):
    tmp = path + '.ptbr-tmp'
    try:
        discard(tmp)  # 'xb' não segue um link deixado neste nome
        with open(tmp, 'xb') as fh:
            fh.write(data)
            fh.flush()
            os.fsync(fh.fileno())
        if os.name != 'nt':  # no Windows o modo só diz "somente leitura", e travaria a troca
            try:
                os.chmod(tmp, stat.S_IMODE(os.stat(path).st_mode))
            except OSError:
                pass  # arquivo novo, ou disco que não aceita mudar o modo
    except OSError:
        discard(tmp)
        raise
    return tmp


def write_atomic(path, data):
    tmp = write_tmp(path, data)
    try:
        os.replace(tmp, path)
    except OSError:
        discard(tmp)
        raise


def discard(path):
    try:
        os.remove(path)
    except OSError:
        pass


def data_dir(game):
    base = os.environ.get('LOCALAPPDATA') if os.name == 'nt' else None
    return os.path.join(base or os.path.expanduser('~/.local/share'), game.key)


def find_file(game_dir, rel):
    """Caminho real de `rel` dentro do jogo, sem diferenciar maiúsculas de minúsculas; None se não existir."""
    path = game_dir
    for part in rel.split('/'):
        direct = os.path.join(path, part)
        if not os.path.exists(direct):
            try:
                direct = next(os.path.join(path, n) for n in os.listdir(path) if n.lower() == part.lower())
            except (OSError, StopIteration):
                return None
        path = direct
    return path if os.path.isfile(path) else None


def missing(game, game_dir):
    """Primeiro arquivo do jogo que falta na pasta, ou None se ela for mesmo a do jogo."""
    return next((rel for rel in [f.rel for f in game.files] + list(game.markers) if not find_file(game_dir, rel)), None)


def game_running(process):
    try:
        if os.name == 'nt':
            # caminho inteiro: pelo nome, o Windows rodaria um tasklist.exe posto na pasta deste programa
            tasklist = os.path.join(os.environ.get('SystemRoot') or r'C:\Windows', 'System32', 'tasklist.exe')
            out = subprocess.run([tasklist, '/FI', f'IMAGENAME eq {process}', '/FO', 'CSV', '/NH'],
                                 stdin=subprocess.DEVNULL, capture_output=True,
                                 creationflags=subprocess.CREATE_NO_WINDOW).stdout
            return process.lower().encode() in out.lower()
        # o PyInstaller aponta LD_LIBRARY_PATH para as bibliotecas dele; o pgrep é do sistema e não pode usá-las
        env = {k: v for k, v in os.environ.items() if k != 'LD_LIBRARY_PATH'}
        if 'LD_LIBRARY_PATH_ORIG' in env:
            env['LD_LIBRARY_PATH'] = env['LD_LIBRARY_PATH_ORIG']
        pattern = f'[{process[0]}]{re.escape(process[1:])}'  # os colchetes evitam achar o próprio pgrep
        return subprocess.run(['pgrep', '-f', pattern], stdin=subprocess.DEVNULL, capture_output=True,
                              env=env).returncode == 0
    except OSError:
        return False


def load_state(game, data):
    """O instalado.json; ilegível ou com tipo errado vale como vazio."""
    def table(value):  # {texto: texto}
        return isinstance(value, dict) and all(isinstance(v, str) for v in value.values())
    try:
        with open(os.path.join(data, 'instalado.json'), encoding='utf-8') as fh:
            state = json.load(fh)
        origins, folders = state.get(ORIGINS, {}), state.get(FOLDERS, {})
        valid = (table(origins) and isinstance(folders, dict) and all(table(v) for v in folders.values())
                 and all(isinstance(state.get(f.name, ''), str) for f in game.files))
    except (OSError, ValueError, AttributeError, RecursionError):
        valid = False
    if not valid:
        return {ORIGINS: {}, FOLDERS: {}}
    for f in game.files:  # anotação antiga, sem origens: veio do original conhecido
        if state.get(f.name):
            origins.setdefault(state[f.name], f.sha)
    return {**state, ORIGINS: origins, FOLDERS: folders}


def folder_key(game_dir):
    return os.path.normcase(os.path.realpath(game_dir))


def known_origins(state, game_dir):
    """O que está anotado para esta pasta vale mais que o anotado só pelo conteúdo."""
    return {**state[ORIGINS], **state[FOLDERS].get(folder_key(game_dir), {})}


def backup_path(game_file, origin, data):
    folder = os.path.join(data, 'original')
    return os.path.join(folder, game_file.name) if origin == game_file.sha else os.path.join(folder, origin, game_file.name)


def load_backup(game_file, origin, data):
    """Bytes da cópia guardada, ou None se ela sumiu ou não é mais a mesma."""
    try:
        saved = read(backup_path(game_file, origin, data))
    except OSError:
        return None
    return saved if sha(saved) == origin else None


def classify(game, game_file, content, origins):
    """(situação do arquivo, SHA-256 do original dele)"""
    digest = sha(content)
    if digest == game_file.sha:
        return 'original', digest
    if digest in origins:
        return 'traduzido', origins[digest]
    if game.accepts and game.accepts(game_file.name, content):
        return 'outra_loja', digest
    return 'desconhecido', None


def unknown_message(game, game_file, content):
    return f'Arquivo do jogo diferente do esperado ({game_file.rel}, código {sha(content)[:12]}). {game.repair}'


def status(game, game_dir, data=None):
    data = data or data_dir(game)
    if not game_dir:
        return Status('sem_pasta', 'Escolha a pasta onde o jogo está instalado.')
    lost = missing(game, game_dir)
    if lost:
        return Status('nao_e_o_jogo', f'Esta pasta não parece ser do {game.title} (não achei {lost}).')
    origins, kinds = known_origins(load_state(game, data), game_dir), set()
    for f in game.files:
        try:
            content = read(find_file(game_dir, f.rel))
        except OSError as exc:
            return Status('desconhecido', f'Não consegui ler {f.rel} ({exc.strerror}).')
        kind, _ = classify(game, f, content, origins)
        if kind == 'desconhecido':
            return Status(kind, unknown_message(game, f, content))
        kinds.add(kind)
    if kinds == {'traduzido'}:
        return Status('traduzido', 'Tradução instalada.', True, True)
    if 'traduzido' in kinds:
        return Status('parcial', 'Instalação incompleta: clique em "Instalar tradução" para terminar ou em '
                                 '"Voltar ao original".', True, True)
    if 'outra_loja' in kinds:
        return Status('outra_loja', 'Jogo em inglês (original, cópia de outra loja).', True)
    return Status('original', 'Jogo em inglês (original).', True)


def describe(game, game_dir='', data=None):
    """O que a instalação vai fazer, para a pessoa ler antes de clicar."""
    valid = game_dir and missing(game, game_dir) is None
    files = []
    for f in game.files:
        folder, _, name = f.rel.rpartition('/')
        if valid:
            folder, name = os.path.split(os.path.abspath(find_file(game_dir, f.rel)))
        else:
            folder = f'pasta do jogo, em {os.path.join(*folder.split("/"))}' if folder else 'pasta do jogo'
        files.append(f'{name}, na pasta:\n    {folder}')
    return '\n'.join([
        'O que "Instalar tradução" faz:',
        'Troca só este arquivo do jogo:' if len(files) == 1 else 'Troca só estes arquivos do jogo:',
        *files,
        'Antes da troca, o original é guardado em:',
        f'    {os.path.join(data or data_dir(game), "original")}',
        '',
        'Nada é instalado no sistema: fora o que está acima, o programa só grava a cópia do original e uma '
        'anotação do que instalou.',
        'Este programa não acessa a internet.',
        'Dá para voltar atrás: o botão "Voltar ao original" devolve os arquivos em inglês.',
    ])


def report(done):
    """Lista, por tipo, dos arquivos que ficaram gravados."""
    lines = []
    for key, label in CHANGE_LABELS.items():
        paths = [c.path for c in done if (c.kind, c.role) == key]
        if paths:
            lines += [f'{label}:'] + [f'    {path}' for path in paths]
    return '\n'.join(lines)


def current_files(game, game_dir, data, running):
    """Confere pasta e jogo fechado e lê os arquivos do jogo: [(arquivo, caminho, bytes)]."""
    st = status(game, game_dir, data)
    if st.code in ('sem_pasta', 'nao_e_o_jogo'):
        raise InstallError(st.message)
    if running(game.process):
        raise InstallError('Feche o jogo antes de continuar.')
    paths = [(f, find_file(game_dir, f.rel)) for f in game.files]
    try:
        return [(f, path, read(path)) for f, path in paths]
    except OSError as exc:
        raise InstallError(f'Não consegui ler os arquivos do jogo ({exc.strerror}).') from exc


def swap(changes, log):
    """Troca todos os arquivos ou nenhum. changes: [(caminho, bytes atuais, bytes novos)]"""
    tmps, done = [], []
    try:
        for path, _, new in changes:
            tmps.append(write_tmp(path, new))
        for tmp, (path, old, new) in zip(tmps, changes):
            os.replace(tmp, path)
            change = Change('regravado' if new == old else 'trocado', 'jogo', os.path.abspath(path))
            log.append(change)
            done.append((path, old, change))
    except OSError as exc:
        for tmp in tmps:
            discard(tmp)
        for path, old, change in done:
            try:
                write_atomic(path, old)
                log.remove(change)  # devolvido: o arquivo ficou como estava
            except OSError:
                pass  # a anotação já foi gravada: a janela mostra "Instalação incompleta" e oferece os dois caminhos
        if isinstance(exc, PermissionError):
            raise InstallError(NO_PERMISSION) from exc
        raise InstallError(f'Não consegui gravar na pasta do jogo ({exc.strerror}).') from exc


def lost_backup(game, game_file):
    return InstallError(f'A cópia guardada do original de {game_file.name} sumiu ou foi alterada. {game.repair}')


def install(game, game_dir, data=None, running=game_running, done=None):
    """Instala e devolve a mensagem. `done` recebe um Change por arquivo gravado, mesmo se falhar no meio."""
    done = [] if done is None else done
    data = data or data_dir(game)
    files = current_files(game, game_dir, data, running)
    state = load_state(game, data)
    originals, origins, unsure = {}, {}, []
    known = known_origins(state, game_dir)
    for f, _, content in files:
        kind, origin = classify(game, f, content, known)
        if kind == 'desconhecido':
            # pode ser a nossa tradução sem anotação: só dá para saber montando a partir da cópia guardada
            origin = f.sha
            unsure.append((f, content))
        original = content if kind in ('original', 'outra_loja') else load_backup(f, origin, data)
        if original is None:
            raise InstallError(unknown_message(game, f, content)) if unsure else lost_backup(game, f)
        originals[f.name], origins[f.name] = original, origin
    try:
        built, message = game.build(originals)
    except ImportError as exc:
        raise InstallError(f'Falta um componente do Python para montar a tradução: {exc.name}.') from exc
    except Exception as exc:
        raise InstallError(f'Esta versão do jogo não é compatível com a tradução. {game.repair}') from exc
    for f, content in unsure:
        if content != built[f.name]:
            raise InstallError(unknown_message(game, f, content))
    def save(role, path, content):
        kind = 'atualizado' if os.path.exists(path) else 'criado'
        write_atomic(path, content)
        done.append(Change(kind, role, os.path.abspath(path)))

    try:
        for f, _, _ in files:
            if load_backup(f, origins[f.name], data) is None:
                path = backup_path(f, origins[f.name], data)
                os.makedirs(os.path.dirname(path), exist_ok=True)
                save('copia', path, originals[f.name])
                if load_backup(f, origins[f.name], data) is None:  # relida: o jogo só muda com a cópia boa
                    raise InstallError(f'A cópia do original gravada em {path} não confere. O jogo não foi alterado.')
        # anotado antes da troca: se ela parar no meio, o que já foi trocado continua reconhecido
        for name, content in built.items():
            state[name] = sha(content)
            state[ORIGINS].setdefault(state[name], origins[name])  # o primeiro fica: é o de quem não tem pasta anotada
            state[FOLDERS].setdefault(folder_key(game_dir), {})[state[name]] = origins[name]
        save('anotacao', os.path.join(data, 'instalado.json'), json.dumps(state, indent=1).encode())
    except OSError as exc:
        raise InstallError(f'Não consegui guardar a cópia do original em {data} ({exc.strerror}). '
                           'O jogo não foi alterado.') from exc
    swap([(path, content, built[f.name]) for f, path, content in files], done)
    return message


def uninstall(game, game_dir, data=None, running=game_running, done=None):
    done = [] if done is None else done
    data = data or data_dir(game)
    files = current_files(game, game_dir, data, running)
    origins, changes = known_origins(load_state(game, data), game_dir), []
    for f, path, content in files:
        kind, origin = classify(game, f, content, origins)
        if kind == 'desconhecido':
            raise InstallError(unknown_message(game, f, content))
        if kind == 'traduzido':
            original = load_backup(f, origin, data)
            if original is None:
                raise lost_backup(game, f)
            changes.append((path, content, original))
    if not changes:
        raise InstallError('Não há tradução instalada nesta pasta.')
    swap(changes, done)
    return 'Jogo de volta ao original (inglês).'
