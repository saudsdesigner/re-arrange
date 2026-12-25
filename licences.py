# Writes site/licences.txt: everything that is built into the Windows program, with
# the licence texts that came with it. Run from here: python licences.py
import glob, json, os, subprocess
meta = json.loads(subprocess.run(['cargo', 'metadata', '--format-version', '1', '--filter-platform', 'x86_64-pc-windows-msvc'], capture_output=True, check=True).stdout)
parts = {p['id']: p for p in meta['packages']}
nodes = {n['id']: n for n in meta['resolve']['nodes']}
todo = [i for i, p in parts.items() if p['name'] == 're-arrange']
seen = set(todo)
while todo:
    for d in nodes[todo.pop()]['deps']:
        # What is only needed to build or to test it is not inside.
        if d['pkg'] not in seen and any(k['kind'] is None for k in d['dep_kinds']):
            seen.add(d['pkg']); todo.append(d['pkg'])
others = sorted((parts[i] for i in seen if parts[i]['source']), key=lambda p: (p['name'], p['version']))
out = ['RE Arrange is built with the work of others. These are their licences.', '', 'Every part, its licence, and where its source is:', '']
out += ['The Rust standard library  MIT OR Apache-2.0  https://github.com/rust-lang/rust']
out += [f"{p['name']} {p['version']}  {p['license'] or 'see its text'}  {p['repository'] or ''}".rstrip() for p in others]
texts, without = {}, []
for file in sorted(glob.glob('app/assets/*')):
    if file.lower().endswith('.txt'):
        texts.setdefault(open(file, encoding='utf8').read().strip(), []).append(os.path.splitext(os.path.basename(file))[0])
for p in others:
    folder = os.path.dirname(p['manifest_path'])
    own = [f for f in sorted(glob.glob(glob.escape(folder) + '/*')) if os.path.isfile(f) and os.path.basename(f).upper().startswith(('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'UNLICENSE', 'COPYRIGHT'))]
    if not own: without.append(f"{p['name']} {p['version']}")
    for f in own:
        texts.setdefault(open(f, encoding='utf8', errors='replace').read().replace('\r', '').strip(), []).append(f"{p['name']} {p['version']}")
if without:
    out += ['', 'These came without a licence text of their own. The licence named above applies:', ', '.join(without)]
line = '=' * 70
for text, names in texts.items():
    out += ['', line, ', '.join(dict.fromkeys(names)), line, '', text]
open('site/licences.txt', 'w', encoding='utf8', newline='\n').write('\n'.join(out) + '\n')
print(len(others), 'parts,', len(texts), 'texts, without one:', len(without))
