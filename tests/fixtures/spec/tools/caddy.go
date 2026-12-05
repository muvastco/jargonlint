package caddyfile

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

type specSpan struct {
	Start int    `json:"start"`
	End   int    `json:"end"`
	Kind  string `json:"kind"`
}

func classify(src string, toks []Token, keyLines map[int]bool) ([]specSpan, bool) {
	var out []specSpan
	cursor := 0
	depth := 0
	lastLine := -1
	for i, t := range toks {
		at := strings.Index(src[cursor:], t.raw)
		if at < 0 {
			return nil, false
		}
		start := cursor + at
		end := start + len(t.raw)
		cursor = end
		first := t.Line != lastLine
		if !t.isComment {
			lastLine = t.Line + strings.Count(t.raw, "\n")
		}
		add := func(kind string) { out = append(out, specSpan{start, end, kind}) }
		switch {
		case t.isComment:
			add("comment")
			continue
		case t.wasQuoted == 0 && t.heredocMarker == "" && t.Text == "{":
			depth++
			continue
		case t.wasQuoted == 0 && t.heredocMarker == "" && t.Text == "}":
			depth--
			continue
		}
		_ = i
		quoted := t.wasQuoted != 0 || t.heredocMarker != ""
		switch {
		case depth == 0 && keyLines[t.Line]:
			add("name")
		case quoted:
			add("quoted")
		case first:
			if strings.HasPrefix(t.Text, "@") {
				add("name")
			} else {
				add("none")
			}
		case strings.HasPrefix(t.Text, "@"):
			add("name")
		default:
			add("quoted")
		}
		if !quoted || t.wasQuoted == '"' || t.heredocMarker != "" {
			body := src[start:end]
			for o := 0; o < len(body); {
				a := strings.IndexByte(body[o:], '{')
				if a < 0 {
					break
				}
				b := strings.IndexByte(body[o+a:], '}')
				if b < 0 {
					break
				}
				inner := body[o+a+1 : o+a+b]
				if inner != "" && !strings.ContainsAny(inner, " \t\n") {
					out = append(out, specSpan{start + o + a, start + o + a + b + 1, "name"})
				}
				o += a + b + 1
			}
		}
	}
	return out, depth == 0
}

func TestSpecDump(t *testing.T) {
	args, _ := os.ReadFile("spec_args.txt")
	parts := strings.Split(strings.TrimSpace(string(args)), "\n")
	files, _ := filepath.Glob(parts[0])
	var out strings.Builder
	out.WriteString("oracle = \"caddy 23ef0d1\"\n")
	for _, f := range files {
		src, err := os.ReadFile(f)
		if err != nil {
			t.Fatal(err)
		}
		toks, err := Lex(src, f, LexOptions{Comments: true, Raw: true})
		if err != nil {
			t.Fatal(f, err)
		}
		blocks, err := Parse(f, src)
		if err != nil {
			t.Fatal(f, err)
		}
		keyLines := map[int]bool{}
		for _, b := range blocks {
			for _, k := range b.Keys {
				keyLines[k.Line] = true
			}
		}
		spans, ok := classify(string(src), toks, keyLines)
		if !ok {
			t.Fatal(f, "unbalanced braces")
		}
		fmt.Fprintf(&out, "\n[[file]]\npath = %q\nspans = [\n", filepath.Base(f))
		for _, s := range spans {
			fmt.Fprintf(&out, "    [%d, %d, %q],\n", s.Start, s.End, s.Kind)
		}
		out.WriteString("]\n")
	}
	if err := os.WriteFile(parts[1], []byte(out.String()), 0o644); err != nil {
		t.Fatal(err)
	}
}
