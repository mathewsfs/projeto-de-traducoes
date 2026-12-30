"""A janela do instalador (tkinter): escolhe o jogo e a pasta, mostra a situação, instala e volta ao original."""
import os
import tkinter
import tkinter.font
from tkinter import filedialog, ttk

from instalador import __version__, deteccao, nucleo
from instalador.jogos import kotor1, spacemarine

GAMES = (kotor1.GAME, spacemarine.GAME)
WRAP = 600  # largura do texto, em pixels


class TextBox(ttk.Frame):
    """Texto só de leitura, que dá para selecionar e copiar, com a altura do conteúdo (rola se não couber)."""

    def __init__(self, parent):
        super().__init__(parent)
        font = tkinter.font.nametofont('TkDefaultFont')
        bold = font.copy()
        bold.configure(weight='bold')
        self.text = tkinter.Text(self, width=1, height=1, wrap='word', font=font, relief='flat', borderwidth=0,
                                 highlightthickness=0, padx=10, pady=8, background='white')
        self.text.tag_configure('heading', font=bold, spacing1=6)
        self.text.tag_configure('path', lmargin1=18, lmargin2=18)
        self.bar = ttk.Scrollbar(self, command=self.text.yview)
        self.text.configure(yscrollcommand=self.scrolled, state='disabled')
        self.text.bind('<Button-1>', lambda e: self.text.focus_set())  # no Windows a seleção só aparece com foco
        self.text.bind('<Configure>', lambda e: self.fit())
        self.columnconfigure(0, weight=1)
        self.rowconfigure(0, weight=1)
        self.text.grid(row=0, column=0, sticky='nsew')

    def scrolled(self, first, last):
        self.bar.set(first, last)
        if float(first) > 0 or float(last) < 1:
            self.bar.grid(row=0, column=1, sticky='ns')
        else:
            self.bar.grid_remove()

    def show(self, content):
        self.text.configure(state='normal')
        self.text.delete('1.0', 'end')
        for line in content.split('\n'):
            tag = 'path' if line.startswith('    ') else 'heading' if line.endswith(':') else ''
            self.text.insert('end', line.strip() + '\n', tag)
        self.text.delete('end-2c', 'end')
        self.text.configure(state='disabled')
        self.bar.grid_remove()
        self.text.yview_moveto(0)
        self.fit()

    def fit(self):
        if self.text.winfo_width() <= 1:  # ainda sem largura: o <Configure> chama de novo
            return
        pixels = self.text.count('1.0', 'end', 'update', 'ypixels') or 0
        pixels = pixels[0] if isinstance(pixels, tuple) else pixels
        line = tkinter.font.nametofont('TkDefaultFont').metrics('linespace')
        room = self.winfo_screenheight() - 330  # o resto da janela e a barra do sistema
        height = -(-min(pixels, room) // line)
        if int(self.text.cget('height')) != height:
            self.text.configure(height=height)


class Window:
    def __init__(self, root, games, find=deteccao.find, data=None, running=nucleo.game_running):
        self.games, self.find, self.data, self.running = games, find, data, running
        self.game_var, self.folder_var = tkinter.StringVar(root), tkinter.StringVar(root)
        self.status_var, self.details_var, self.result_var = (tkinter.StringVar(root) for _ in range(3))

        frame = ttk.Frame(root, padding=16)
        frame.grid(sticky='nsew')
        root.columnconfigure(0, weight=1)
        root.rowconfigure(0, weight=1)
        frame.columnconfigure(1, weight=1)
        ttk.Label(frame, text='Jogo:').grid(row=0, column=0, sticky='w', pady=4)
        ttk.Combobox(frame, textvariable=self.game_var, values=[g.title for g in games], state='readonly').grid(
            row=0, column=1, columnspan=2, sticky='ew', padx=(8, 0), pady=4)
        # o campo ocupa uma linha inteira: caminho de jogo é comprido
        ttk.Label(frame, text='Pasta do jogo:').grid(row=1, column=0, columnspan=2, sticky='w', pady=(8, 0))
        ttk.Button(frame, text='Procurar…', command=self.browse).grid(row=1, column=2, sticky='e', pady=(8, 4))
        self.entry = ttk.Entry(frame, textvariable=self.folder_var, width=80)
        self.entry.grid(row=2, column=0, columnspan=3, sticky='ew')
        ttk.Label(frame, textvariable=self.status_var, wraplength=WRAP, font=('TkDefaultFont', 11, 'bold')).grid(
            row=3, column=0, columnspan=3, sticky='w', pady=(14, 4))
        # a mesma caixa mostra o que vai acontecer e, depois do clique, o que foi feito
        self.box = TextBox(frame)
        self.box.grid(row=4, column=0, columnspan=3, sticky='nsew', pady=(4, 14))
        frame.rowconfigure(4, weight=1)
        buttons = ttk.Frame(frame)
        buttons.grid(row=5, column=0, columnspan=3, sticky='w')
        self.install_btn = ttk.Button(buttons, text='Instalar tradução', command=lambda: self.act(nucleo.install))
        self.uninstall_btn = ttk.Button(buttons, text='Voltar ao original', command=lambda: self.act(nucleo.uninstall))
        self.install_btn.grid(row=0, column=0, padx=(0, 8))
        self.uninstall_btn.grid(row=0, column=1)

        found = next(((g, d) for g in games for d in [find(g)] if d), (games[0], ''))
        self.game_var.set(found[0].title)
        self.folder_var.set(found[1])
        self.entry.after_idle(self.entry.xview_moveto, 1)  # caminho maior que o campo: mostra o fim
        self.refresh()
        self.game_var.trace_add('write', lambda *_: self.folder_var.set(self.find(self.game) or ''))
        self.folder_var.trace_add('write', lambda *_: self.refresh())

    @property
    def game(self):
        return next(g for g in self.games if g.title == self.game_var.get())

    @property
    def folder(self):
        return self.folder_var.get().strip().strip('"').strip()

    def browse(self):
        chosen = filedialog.askdirectory(title=f'Pasta do {self.game.title}', initialdir=self.folder or None)
        if chosen:
            self.folder_var.set(os.path.normpath(chosen))

    def refresh(self, result=''):
        st = nucleo.status(self.game, self.folder, self.data)
        self.status_var.set(st.message)
        self.details_var.set(nucleo.describe(self.game, self.folder, self.data))
        self.install_btn.state(['!disabled' if st.can_install else 'disabled'])
        self.uninstall_btn.state(['!disabled' if st.can_uninstall else 'disabled'])
        self.result_var.set(result)
        self.box.show(result or self.details_var.get())

    def act(self, action):
        done = []
        try:
            message = action(self.game, self.folder, self.data, running=self.running, done=done)
        except nucleo.InstallError as exc:
            self.refresh(self.failure(str(exc), done))
        except Exception as exc:  # erro inesperado: mostrar em vez de sumir
            self.refresh(self.failure(f'Erro inesperado: {exc!r}', done))
        else:
            self.refresh(self.success(action, message, done))

    def success(self, action, message, done):
        parts = [message, 'O que foi feito agora:', nucleo.report(done)]
        if action is nucleo.uninstall:
            parts += ['Nada foi criado nem apagado. A cópia do original e a anotação continuam guardadas em:',
                      f'    {self.data or nucleo.data_dir(self.game)}']
        else:
            if not any(c.role == 'copia' for c in done):
                parts.append('A cópia do original já estava guardada e não foi mexida.')
            parts.append('Nenhum outro arquivo foi criado ou alterado.')
        return '\n'.join(parts)

    def failure(self, message, done):
        if not done:
            return f'{message}\nNenhum arquivo foi criado ou alterado.'
        return '\n'.join([message, 'Antes de parar, o programa gravou:', nucleo.report(done),
                          'Nenhum outro arquivo ficou criado ou alterado.'])


def main():
    if os.name == 'nt':
        import ctypes
        try:
            ctypes.windll.shcore.SetProcessDpiAwareness(1)  # sem isso a janela sai borrada em tela com escala
        except (AttributeError, OSError):
            pass
    root = tkinter.Tk()
    root.title(f'Traduções pt-BR {__version__}')
    if os.name != 'nt':
        ttk.Style(root).theme_use('clam')  # o tema padrão do Tk no Linux é o dos anos 90
    Window(root, GAMES)
    root.mainloop()
