"""Validação offline em diretório privado. Não copia arquivos do piloto."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

DOC = Path(__file__).resolve().parent
ROOT = DOC.parents[1]
BASE = 'ff34a7c2b75b00342afb528dd132295af0ee3813'
VERSOES = ('040', '041', '050')


def tabela(casos, logs):
    erros = []
    for log in logs:
        falhas = re.findall(r'^([A-Z]\w+)\.(\d+): (.*)$', log, re.M)
        erros.append({k: (int(n), msg) for k, n, msg in falhas})
        assert 'test result: ok' in log or falhas, 'Falha no executor'
        turnos = [json.loads(s) for s in log.splitlines() if s.startswith('{"caso":')]
        assert {t['caso'] for t in turnos} == set(casos)
        print(len(turnos), 'turnos;', sum(t['chamadas'] for t in turnos), 'chamadas simuladas')
    assert not erros[2], erros[2]
    linhas = ['# Comparação local por roteiro', '',
              '✓ = todos os turnos avaliados passaram. Falhas: primeiro turno divergente, saldo ativo em centavos e etapa observada. NS = função ou contrato sem suporte naquela versão. A execução para na primeira divergência do caso. A proposta é simulada em todas as colunas.', '',
              '| Caso | Turnos | 0.4.0 | 0.4.1 | 0.5.0 |', '|---|---:|---|---|---|']
    for k, caso in sorted(casos.items()):
        passos = caso['passos']
        notas = []
        for falhas in erros:
            if k not in falhas:
                notas.append('✓')
                continue
            n, msg = falhas[k]
            x = passos[n - 1]
            saldo = msg.split()[0]
            if 'conferir a mensagem' in msg:
                etapa = 'NS/adaptador'
            elif '✅' in msg and saldo != str(x['saldo']):
                etapa = 'registro incorreto'
            elif 'IA=0' in msg and x['chamadas'] == 1:
                etapa = 'resposta local'
            elif 'pend=true' in msg and not x['pendente']:
                etapa = 'pendência indevida'
            else:
                etapa = 'decisão/resposta'
            notas.append(f'{n}: {saldo} · {etapa}')
        linhas.append(f'| {k} | {len(passos)} | ' + ' | '.join(notas) + ' |')
    return '\n'.join(linhas) + '\n'


def executar(destino):
    logs = []
    for v in VERSOES:
        d = destino / v
        d.mkdir()
        env = dict(os.environ, TMPDIR=str(destino), CARGO_NET_OFFLINE='true',
                   CARGO_TARGET_DIR=str(destino / ('target' + v)))
        def cargo(*args, **opcoes):
            return subprocess.run(['cargo', *args], cwd=d, env=env, **opcoes)
        if v != '050':
            fontes = subprocess.check_output(['git', 'archive', BASE, 'src', 'Cargo.lock',
                                              'Cargo.toml', 'docs', 'catalogo.txt'], cwd=ROOT)
            subprocess.run(['tar', 'xf', '-'], cwd=d, input=fontes, check=True)
            if v == '041':
                subprocess.run(['git', 'apply', DOC / 'v041.patch'], cwd=d, check=True)
        else:
            for nome in ('Cargo.lock', 'Cargo.toml', 'catalogo.txt'):
                shutil.copy(ROOT / nome, d)
            shutil.copytree(ROOT / 'src', d / 'src')
            shutil.copytree(ROOT / 'docs/v0.4.0', d / 'docs/v0.4.0')
            (d / 'docs/v0.5.0').mkdir()
            shutil.copy(DOC / 'casos.json', d / 'docs/v0.5.0')
        for args in [('fmt', '--check'), ('clippy', '--locked', '--all-targets', '--', '-D', 'warnings'),
                     ('test', '--locked'), ('test', '--release', '--locked'), ('build', '--release', '--locked'),
                     ('test', '--release', '--locked', 'reentregas_1800', '--', '--nocapture')]:
            cargo(*args, check=True)
        if v == '040':
            (d / 'docs/v0.5.0').mkdir()
            with (d / 'src/main.rs').open('a') as f:
                f.write('\n#[cfg(test)]\nmod roteiro;\n')
            subprocess.run(['git', 'apply', '--include=src/roteiro.rs', DOC / 'v041.patch'], cwd=d, check=True)
        shutil.copy(DOC / 'casos.json', d / 'docs/v0.5.0')
        env['BRASA_TRACO'] = '1'
        r = cargo('test', '--locked', 'roteiro::roteiros', '--', '--nocapture',
                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        (destino / (v + '.log')).write_text(r.stdout)
        logs.append(r.stdout)
    (destino / 'MATRIZ.md').write_text(tabela(json.loads((DOC / 'casos.json').read_text()), logs))


if __name__ == '__main__':
    os.umask(0o077)
    d = Path(tempfile.mkdtemp(prefix='brasa-validacao-'))
    print('Resultados e artefatos locais:', d, flush=True)
    executar(d)
