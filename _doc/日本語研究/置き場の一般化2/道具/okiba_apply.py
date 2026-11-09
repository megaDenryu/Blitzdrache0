# Gemini の結果(置き換えの JSON)を、作業ツリーへ当てる道具。
# 使い方:
#   python okiba_apply.py plan  <結果.json> [...]      衝突・当たらない件・残りを報告する(書き換えない)
#   python okiba_apply.py mv    <結果.json> [...]      ファイル名とフォルダー名を git mv する(中身は変えない)
#   python okiba_apply.py apply <結果.json> [...]      中身を書き換える(git mv の後のパスへ)
# 上書きの表 overrides.json(あれば): {"全体": {旧識別子: 新}, "ファイル": {"パス|旧": 新}, "捨てる": ["パス:行|旧", ...]}
import sys, json, re, subprocess, collections, pathlib, os
ROOT = pathlib.Path(__file__).resolve().parents[4]  # 道具 → 置き場の一般化2 → 日本語研究 → _doc → リポジトリの根
HERE = pathlib.Path(__file__).parent
W = r'[\w]'
KEEP = ['ビルド専用置き場', '観点の候補置き場', '観点の候補の置き場', '"プロジェクト置き場"']

def git(*a):
    return subprocess.run(['git', '-c', 'core.quotepath=false', *a], cwd=ROOT, capture_output=True, text=True, encoding='utf-8').stdout

def load(files):
    ov = {}
    p = HERE / 'overrides.json'
    if p.exists(): ov = json.loads(p.read_text(encoding='utf-8'))
    drop = set(ov.get('捨てる', []))
    ident = collections.defaultdict(dict)      # path -> {旧: 新}
    lines = collections.defaultdict(list)      # path -> [(行, 旧, 新)]
    bad = []
    for f in files:
        data = json.loads(pathlib.Path(f).read_text(encoding='utf-8'))
        for e in data.get('置き換え', []):
            loc = e.get('場所', ''); old = e.get('旧', ''); new = e.get('新', '')
            m = re.match(r'^(.*?):(\d+)$', loc)
            path, ln = (m.group(1), int(m.group(2))) if m else (loc, 0)
            path = path.replace('\\', '/').removeprefix('./')
            if not old or old == new: continue
            if f'{path}:{ln}|{old}' in drop or f'{path}|{old}' in drop: continue
            if e.get('種類') == '識別子' and re.fullmatch(r"'?[\w]+", old) and re.fullmatch(r"'?[\w]+", new):
                ident[path][old] = new
            else:
                if e.get('種類') == '識別子': bad.append(('識別子の形でない', loc, old, new))
                lines[path].append((ln, old, new))
    for k, v in ov.get('ファイル', {}).items():
        path, old = k.split('|', 1); ident[path][old] = v
    for path in ident:
        for old in list(ident[path]):
            if old in ov.get('全体', {}): ident[path][old] = ov['全体'][old]
    return ident, lines, bad, ov

DEFER = ('crates/blitz_file/', 'crates/blitz_editor_core/', 'crates/blitz_editor/', 'crates/blitz_editor_view/')
def deferred_tokens(tokens):
    """後に回す4クレートの中に現れる識別子(ほかのクレートでも替えない)"""
    # 4クレートで宣言された名前(型・関数・モジュール・定数・公開の欄・列挙子)だけ。ローカルの変数は他のクレートから見えない
    out = set()
    for t in tokens:
        if t.startswith("'"): continue
        e = re.escape(t)
        pat = rf'((fn|struct|enum|trait|type|mod|const|static|macro_rules!)\s+{e}(?![\w])|pub(\([^)]*\))?\s+{e}\s*:|^\s*{e}(?![\w])\s*[,({{])'
        r = subprocess.run(['git', 'grep', '-l', '-P', pat, '--', *DEFER], cwd=ROOT, capture_output=True, text=True, encoding='utf-8')
        if r.stdout.strip(): out.add(t)
    return out

def filter_defer(ident, lines):
    if os.environ.get('OKIBA_ALL'): return ident, lines, set()
    ovp = HERE / 'overrides.json'
    ov = json.loads(ovp.read_text(encoding='utf-8')) if ovp.exists() else {}
    keep = ov.get('残す識別子', []) + ['try_osの利用者の状態の置き場', 'try_実行ファイル置き場', 'WEBの画面の置き場の名前']
    glob_keep = {k for k in keep if '@' not in k}
    loc_keep = [k.split('@') for k in keep if '@' in k]
    def kept(p, t):
        return t in glob_keep or any(t == a and p.startswith(b) for a, b in loc_keep) or (t == 'try_from置き場' and p.startswith('crates/blitz_game_dll_loader/'))
    ident = {p: {o: n for o, n in d.items() if not kept(p, o)} for p, d in ident.items() if not p.startswith(DEFER)}
    dpat = [re.compile(r'(?<![\w])' + re.escape(t) + r'(?![\w])') for t in glob_keep]
    lines = {p: [x for x in v if not any(q.search(x[1]) for q in dpat)] for p, v in lines.items() if not p.startswith(DEFER)}
    return ident, lines, glob_keep

def token_map(ident):
    tm = collections.defaultdict(lambda: collections.defaultdict(list))
    for path, d in ident.items():
        for o, n in d.items(): tm[o][n].append(path)
    return tm

def resolved(tm, ov):
    """識別子ごとに、全部のファイルで新名が1つに決まるもの"""
    r = {}
    for o, d in tm.items():
        if o in ov.get('全体', {}): r[o] = ov['全体'][o]
        elif len(d) == 1: r[o] = next(iter(d))
    return r

def tracked():
    out = git('ls-files', '-z').split('\0')
    skip = ('.claude/GlobalAI/', 'editor_web/', 'crates/editor_server/', '_doc/日本語研究/', '_doc/検査報告/', '_doc/開発スレッド/', '_doc/計測/', '_doc/ブレスト/')
    return [p for p in out if p and not p.startswith(skip) and '/命令/' not in p and '/報告/' not in p and '/分析/' not in p and not p.endswith('検収.md')]

def renames(tm, ov):
    rv = resolved(tm, ov)
    seg_map, unknown = {}, set()
    plan = []
    for p in tracked():
        parts = p.split('/')
        if not any('置き場' in s for s in parts): continue
        if p.startswith(DEFER) and not os.environ.get('OKIBA_ALL'): continue
        if p.startswith('_doc/'):
            # 裁定待ちの語のファイルは、モジュールの名前に合わせる
            if '/裁定待ちの語/' not in p: continue
        newparts = []
        for s in parts:
            if '置き場' not in s: newparts.append(s); continue
            stem, ext = (s.rsplit('.', 1) + [''])[:2] if '.' in s else (s, '')
            key = '/'.join(parts[:parts.index(s) + 1])
            if key in ov.get('区切り', {}): ns = ov['区切り'][key].rsplit('.', 1)[0] if ext else ov['区切り'][key]
            elif stem in rv: ns = rv[stem]
            else: unknown.add(stem); ns = stem
            seg_map[s] = ns + ('.' + ext if ext else '')
            newparts.append(seg_map[s])
        np_ = '/'.join(newparts)
        if np_ != p: plan.append((p, np_))
    return plan, seg_map, unknown

def read(path):
    b = (ROOT / path).read_bytes()
    bom = b.startswith(b'\xef\xbb\xbf')
    return bom, b[3:].decode('utf-8') if bom else b.decode('utf-8')

def write(path, bom, text):
    (ROOT / path).write_bytes((b'\xef\xbb\xbf' if bom else b'') + text.encode('utf-8'))

def apply_file(text, lns, ids):
    miss = []
    L = text.splitlines(keepends=True)
    for ln, old, new in sorted(lns, key=lambda x: -len(x[1])):
        cands = [ln - 1] + [ln - 1 + d for r in range(1, 31) for d in (-r, r)] if ln else range(len(L))
        done = False
        for i in cands:
            if 0 <= i < len(L) and old in L[i]:
                L[i] = L[i].replace(old, new); done = True; break
        if not done: miss.append((ln, old, new))
    text = ''.join(L)
    for old in sorted(ids, key=len, reverse=True):
        pat = re.compile(r'(?<![\w\'])' + re.escape(old) + r'(?![\w])') if not old.startswith("'") else re.compile(re.escape(old) + r'(?![\w])')
        text = pat.sub(ids[old], text)
    return text, miss

def main():
    mode, files = sys.argv[1], sys.argv[2:]
    ident, lines, bad, ov = load(files)
    ident, lines, dt = filter_defer(ident, lines)
    if dt: print(f'後に回す4クレートに現れるため替えない識別子: {len(dt)}')
    tm = token_map(ident)
    plan, seg_map, unknown = renames(tm, ov)
    if mode == 'plan':
        conf = {o: {n: ps for n, ps in d.items()} for o, d in tm.items() if len(d) > 1 and o not in ov.get('全体', {})}
        print(f'識別子の件: {sum(len(d) for d in ident.values())} / 行の件: {sum(len(v) for v in lines.values())} / 形の悪い件: {len(bad)}')
        for b in bad[:20]: print('形', *b)
        print(f'新名が割れた識別子: {len(conf)}')
        for o, d in sorted(conf.items()):
            print(' ', o, '=>', ' | '.join(f'{n} ({len(ps)}: {ps[0]})' for n, ps in d.items()))
        print(f'改名するパス: {len(plan)} / 名前の決まらない区切り: {len(unknown)}')
        # 当たらない行の件と、残り
        res = []; miss_all = []
        tg = set()
        for f in files:
            g = re.match(r'結果_([A-Z]\d)', pathlib.Path(f).name)
            if g:
                tl = pathlib.Path(f).parent / f'対象_{g.group(1)}.md'
                tg |= {l[2:].strip() for l in tl.read_text(encoding='utf-8').splitlines() if l.startswith('- ')}
        for path in sorted(set(ident) | set(lines) | tg):
            if not (ROOT / path).exists(): miss_all.append((path, 0, 'ファイルが無い', '')); continue
            bom, t = read(path)
            nt, miss = apply_file(t, lines.get(path, []), ident.get(path, {}))
            miss_all += [(path, *m) for m in miss]
            for i, l in enumerate(nt.splitlines(), 1):
                s = l
                for k in KEEP: s = s.replace(k, '')
                if '置き場' in s and '旧称' not in s and '旧名' not in s: res.append(f'{path}:{i}\t{l.strip()[:200]}')
        print(f'当たらない行の件: {len(miss_all)}')
        for m in miss_all[:40]: print('  外', m)
        out = HERE / ('残り_' + pathlib.Path(files[0]).stem + '.txt')
        out.write_text('\n'.join(res), encoding='utf-8')
        print(f'当てた後に残る行: {len(res)} -> {out}')
    elif mode == 'mv':
        for old, new in plan:
            if old == new: continue
            (ROOT / new).parent.mkdir(parents=True, exist_ok=True)
            r = subprocess.run(['git', 'mv', old, new], cwd=ROOT, capture_output=True, text=True, encoding='utf-8')
            print(('ok ' if r.returncode == 0 else 'NG ' + r.stderr.strip()), old, '->', new)
    elif mode == 'apply':
        moved = dict(plan)
        mp = HERE / 'mv_paths.txt'
        if mp.exists():
            xs = mp.read_text(encoding='utf-8').splitlines(); moved.update(dict(zip(xs[0::2], xs[1::2])))
            moved = {k: v.replace('格納先.rs.rs', '格納先.rs') for k, v in moved.items()}
        changed, dirty, miss_all = [], [], []
        for path in sorted(set(ident) | set(lines)):
            cur = moved.get(path, path)
            if not (ROOT / cur).exists(): miss_all.append((path, 0, 'ファイルが無い', '')); continue
            mine = set((HERE / 'changed_all.txt').read_text(encoding='utf-8').splitlines()) if (HERE / 'changed_all.txt').exists() else set()
            if cur not in mine and git('diff', '--name-only', '--', cur).strip(): dirty.append(cur); continue
            bom, t = read(cur)
            nt, miss = apply_file(t, lines.get(path, []), ident.get(path, {}))
            miss_all += [(cur, *m) for m in miss]
            if nt != t: write(cur, bom, nt); changed.append(cur)
        (HERE / 'changed.txt').write_text('\n'.join(changed), encoding='utf-8')
        print(f'書き換えた: {len(changed)} / ほかの体の未コミットの変更で飛ばした: {dirty} / 当たらない: {len(miss_all)}')
        for m in miss_all[:60]: print('  外', m)
    elif mode == 'resolve':
        # 名前が割れた識別子を、宣言のあるファイルの新名にそろえる(overrides.json の「全体」へ足す)
        ovp = HERE / 'overrides.json'
        ov2 = json.loads(ovp.read_text(encoding='utf-8')) if ovp.exists() else {}
        g = ov2.setdefault('全体', {})
        for o, d in tm.items():
            if len(d) < 2 or o in g: continue
            e = re.escape(o.lstrip("'"))
            pat = re.compile(rf'((fn|struct|enum|trait|type|mod|const|static|class|function|interface|macro_rules!)\s+{e}(?![\w])|pub(\([^)]*\))?\s+{e}\s*:|^\s*{e}(?![\w])\s*[,({{])', re.M)
            decl = [n for n, ps in d.items() for p in ps if (ROOT / p).exists() and pat.search(read(p)[1])]
            if len(set(decl)) == 1: g[o] = decl[0]; print('そろえる', o, '->', decl[0])
            else: print('ローカルか不明のまま', o, {n: len(ps) for n, ps in d.items()}, '宣言:', decl)
        ovp.write_text(json.dumps(ov2, ensure_ascii=False, indent=1), encoding='utf-8')
    elif mode == 'segs':
        print(json.dumps(seg_map, ensure_ascii=False, indent=0))
    elif mode == 'paths':
        # 改名したパスの区切りを、生きているファイル全体で置き換える(パスの中に現れるものだけ)
        xs = (HERE / 'mv_paths.txt').read_text(encoding='utf-8').splitlines()
        segs = {}
        for a, b in zip(xs[0::2], xs[1::2]):
            b = b.replace('格納先.rs.rs', '格納先.rs')
            for x, y in zip(a.split('/'), b.split('/')):
                if x != y and x.split('.')[0] != '置き場': segs[x] = y
        full = {a: b.replace('格納先.rs.rs', '格納先.rs') for a, b in zip(xs[0::2], xs[1::2])}
        full.update({a.rsplit('/', 1)[0]: b.replace('格納先.rs.rs', '格納先.rs').rsplit('/', 1)[0] for a, b in zip(xs[0::2], xs[1::2]) if a.rsplit('/', 1)[0] != b.rsplit('/', 1)[0]})
        pats = [(re.compile(r'(?<=[/"`(\s\\])' + re.escape(o) + r'(?=[/"`)\s\\#:]|$)', re.M), n) for o, n in sorted(segs.items(), key=lambda x: -len(x[0]))]
        exts = ('.rs', '.ts', '.md', '.toml', '.json', '.csv', '.txt', '.iss', '.html', '.ps1', '.sh', '.py', '.yml', '.yaml')
        changed, dirty = [], []
        mine = set((HERE / 'changed_all.txt').read_text(encoding='utf-8').splitlines())
        for p in tracked():
            if not p.endswith(exts) or not (ROOT / p).exists(): continue
            bom, t = read(p)
            if not any(o in t for o in segs): continue
            nt = t
            for a in sorted(full, key=len, reverse=True): nt = nt.replace(a, full[a])
            for pat, n in pats: nt = pat.sub(n, nt)
            if nt == t: continue
            if p not in mine and git('diff', '--name-only', '--', p).strip(): dirty.append(p); continue
            write(p, bom, nt); changed.append(p)
        (HERE / 'changed_paths.txt').write_text('\n'.join(changed), encoding='utf-8')
        print(f'パスの区切りを替えた: {len(changed)} / 飛ばした: {dirty}')

if __name__ == '__main__':
    main()
