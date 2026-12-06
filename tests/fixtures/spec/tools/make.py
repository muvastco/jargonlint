import glob, os, re, sys
DIRECTIVES = {'include','-include','sinclude','ifeq','ifneq','ifdef','ifndef','else','endif','define','endef','export','unexport','override','private','vpath','undefine'}
NAMED_ARG = {'ifdef','ifndef','define','undefine','export','unexport'}
FUNCS = {'subst','patsubst','strip','findstring','filter','filter-out','sort','word','words','wordlist','firstword','lastword','dir','notdir','suffix','basename','addsuffix','addprefix','join','wildcard','realpath','abspath','error','warning','info','shell','origin','flavor','foreach','if','or','and','intcmp','call','eval','file','value','let','guile'}
FIRST_NAME = {'foreach','call','let','origin','flavor','value'}
ASSIGN = re.compile(r'^(\s*)((?:override\s+|export\s+|private\s+)*)([^\s:#=!?+$()]+|\$[({][^)}]*[)}])\s*(::?=|:::=|\?=|\+=|!=|=)')
WORD = re.compile(r'[A-Za-z_][\w-]*')
def refs(line, base, out):
    i = 0
    while True:
        i = line.find('$', i)
        if i < 0 or i + 1 >= len(line): return
        c = line[i+1]
        if c == '$': i += 2; continue
        if c in '({':
            m = re.match(r'[A-Za-z_][\w.-]*', line[i+2:])
            if m:
                w = m.group(); s = base + i + 2; e = s + len(w)
                after = line[i+2+len(w):i+3+len(w)]
                if w in FUNCS and after in (' ', '\t'):
                    if w != 'shell':
                        depth = 0
                        for j in range(e - base, len(line)):
                            depth += {'(': 1, ')': -1}.get(line[j], 0)
                            if depth < 0:
                                out.append((e, base + j, 'none'))
                                break
                    out.append((s, e, 'none'))
                    if w in FIRST_NAME:
                        a = re.match(r'\s*([A-Za-z_][\w.-]*)\s*[,)]', line[i+2+len(w):])
                        if a: out.append((base+i+2+len(w)+a.start(1), base+i+2+len(w)+a.end(1), 'name'))
                elif after in (')', '}', ':'):
                    out.append((s, e, 'name'))
        i += 2
def comment_at(line):
    i = 0
    depth = 0
    while i < len(line):
        c = line[i]
        if c == '\\': i += 2; continue
        if c == '#': return i
        i += 1
    return -1
def classify(src):
    out = []
    lines = src.split('\n')
    pos = 0; offs = []
    for l in lines: offs.append(pos); pos += len(l) + 1
    i = 0; in_rule = False; in_define = 0
    while i < len(lines):
        start = i; logical = lines[i]
        while logical.endswith('\\') and i + 1 < len(lines):
            i += 1; logical = logical + '\n' + lines[i]
        base = offs[start]; i += 1
        first = (logical.split() or [''])[0]
        if in_define:
            if first == 'endef': in_define -= 1; out.append((base + logical.index('endef'), base + logical.index('endef') + 5, 'none'))
            elif first == 'define': in_define += 1
            continue
        if logical.startswith('\t') and in_rule:
            continue
        if not logical.strip():
            continue
        c = comment_at(logical)
        if c >= 0:
            out.append((base + c, base + len(logical), 'comment'))
            body = logical[:c]
        else:
            body = logical
        if not body.strip():
            continue
        refs(body, base, out)
        lead = len(body) - len(body.lstrip())
        assign = ASSIGN.match(body)
        if first in DIRECTIVES and not (first in ('override', 'export', 'private') and assign):
            in_rule = False if first not in ('else', 'endif', 'ifeq', 'ifneq', 'ifdef', 'ifndef') else in_rule
            out.append((base + lead, base + lead + len(first), 'none'))
            rest = body[lead+len(first):]
            if first in NAMED_ARG:
                for m in WORD.finditer(rest):
                    if first == 'define' and m.group() in ('override',): continue
                    if rest[:m.start()].strip() and first == 'define': break
                    out.append((base + lead + len(first) + m.start(), base + lead + len(first) + m.end(), 'name'))
                    if first in ('define','undefine'): break
                if first == 'define': in_define = 1
            continue
        m = assign
        if m:
            for d in m.group(2).split():
                s = base + body.index(d, m.start(2)); out.append((s, s + len(d), 'none'))
            if not m.group(3).startswith('$'):
                out.append((base + m.start(3), base + m.end(3), 'name'))
            in_rule = False
            continue
        if re.search(r'(?<!:):(?!=)', body.split('=')[0]):
            in_rule = True
            continue
    return out
out = ['oracle = "GNU make manual"']
for path in sorted(glob.glob(sys.argv[1])):
    src = open(path, encoding='utf-8').read()
    out.append('')
    out.append('[[file]]')
    out.append('path = "%s"' % os.path.basename(path))
    out.append('spans = [')
    for s, e, k in sorted(classify(src)):
        out.append('    [%d, %d, "%s"],' % (len(src[:s].encode()), len(src[:e].encode()), k))
    out.append(']')
open(sys.argv[2], 'w').write('\n'.join(out) + '\n')
