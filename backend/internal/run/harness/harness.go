// Package harness writes the programs that check a problem (spec 009): the
// learner's function, the inputs as literals or generators of its language,
// one timed call per case, and the results behind a marker. It is the
// adapter between run and the languages of the runner; the clock calls and
// generators in it are text for the sandbox.
package harness

import (
	"bytes"
	"encoding/json"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"unicode"

	"katalab/internal/run"
)

// Writer implements run.Harness.
type Writer struct{}

var _ run.Harness = Writer{}

// Compose implements run.Harness.
func (Writer) Compose(language, source string, p run.Problem, cases []int, marker string) (string, map[string]string, error) {
	h, err := compose(language, source, p, cases, marker)
	return h.source, h.files, err
}

// value is a JSON value read with numbers kept as text.
func value(raw json.RawMessage) (any, error) {
	d := json.NewDecoder(bytes.NewReader(raw))
	d.UseNumber()
	var v any
	err := d.Decode(&v)
	return v, err
}

// harnessed is a program ready for the runner: the learner's text with the
// harness, and files beside it.
type harnessed struct {
	source string
	files  map[string]string
}

// compose puts the harness of a language around the learner's source. The
// harness calls the function for the cases given and prints each result as
// one line: marker, then [index, result] as JSON.
func compose(language, source string, p run.Problem, cases []int, marker string) (harnessed, error) {
	args := make([][]any, len(cases))
	for i, n := range cases {
		c := p.Cases[n]
		if len(c.Generate) > 0 {
			if len(c.Generate) != len(p.Params) {
				return harnessed{}, fmt.Errorf("case %d generates %d arguments for %d parameters", n, len(c.Generate), len(p.Params))
			}
			for _, g := range c.Generate {
				if g.Ints == 0 && g.Text == 0 {
					v, err := value(g.Value)
					if err != nil {
						return harnessed{}, fmt.Errorf("case %d: %w", n, err)
					}
					args[i] = append(args[i], v)
				} else {
					args[i] = append(args[i], g)
				}
			}
			continue
		}
		if len(c.Args) != len(p.Params) {
			return harnessed{}, fmt.Errorf("case %d has %d arguments for %d parameters", n, len(c.Args), len(p.Params))
		}
		for _, a := range c.Args {
			v, err := value(a)
			if err != nil {
				return harnessed{}, fmt.Errorf("case %d: %w", n, err)
			}
			args[i] = append(args[i], v)
		}
	}
	h := harness{p: p, cases: cases, args: args, marker: marker}
	switch language {
	case "python":
		return harnessed{source: source + h.python()}, nil
	case "go":
		return harnessed{source: source, files: map[string]string{"harness.go": h.golang()}}, nil
	case "rust":
		return harnessed{source: source + h.rust()}, nil
	case "cpp":
		return harnessed{source: source + h.cpp()}, nil
	case "c":
		return harnessed{source: source + h.c()}, nil
	}
	return harnessed{}, fmt.Errorf("no harness for %q", language)
}

type harness struct {
	p      run.Problem
	cases  []int
	args   [][]any
	marker string
}

// genKind tells whether some case makes a text (true) or ints (false).
func (h harness) genKind(text bool) bool {
	for _, a := range h.args {
		for _, v := range a {
			if g, ok := v.(run.Gen); ok && (g.Text > 0) == text {
				return true
			}
		}
	}
	return false
}

// generates tells whether some case makes its arguments.
func (h harness) generates() bool {
	for _, a := range h.args {
		for _, v := range a {
			if _, ok := v.(run.Gen); ok {
				return true
			}
		}
	}
	return false
}

func (h harness) uses(t string) bool {
	return h.p.Result.Type == t || slices.ContainsFunc(h.p.Params, func(p run.Param) bool { return p.Type == t })
}

// camel turns snake_case into camelCase.
func camel(s string) string {
	parts := strings.Split(s, "_")
	for i := 1; i < len(parts); i++ {
		if parts[i] != "" {
			r := []rune(parts[i])
			r[0] = unicode.ToUpper(r[0])
			parts[i] = string(r)
		}
	}
	return strings.Join(parts, "")
}

func list[T any](v any, f func(any) T) []T {
	a, _ := v.([]any)
	out := make([]T, len(a))
	for i, x := range a {
		out[i] = f(x)
	}
	return out
}

func num(v any) string {
	if n, ok := v.(json.Number); ok {
		return n.String()
	}
	return "0"
}

func str(v any) string { s, _ := v.(string); return s }

func boolean(v any) bool { b, _ := v.(bool); return b }

// --- Python -----------------------------------------------------------------

func (h harness) python() string {
	var b strings.Builder
	b.WriteString("\n\n# --- KataLab's harness: it calls your function. ---\n")
	b.WriteString("import json as _katalab_json\nimport time as _katalab_time\n")
	if h.generates() {
		b.WriteString(`def _katalab_next(state):
    state = (state + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
    z = state
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
    return state, z ^ (z >> 31)
def _katalab_ints(n, lo, hi, seed):
    out, state = [], seed
    for _ in range(n):
        state, z = _katalab_next(state)
        out.append(lo + z % (hi - lo + 1))
    return out
def _katalab_text(n, alphabet, seed):
    out, state = [], seed
    for _ in range(n):
        state, z = _katalab_next(state)
        out.append(alphabet[z % len(alphabet)])
    return "".join(out)
`)
	}
	if h.uses("list") {
		b.WriteString(`def _katalab_list(a):
    head = None
    for v in reversed(a):
        head = ListNode(v, head)
    return head
def _katalab_from_list(node):
    out = []
    while node is not None and len(out) <= 100000:
        out.append(node.val)
        node = node.next
    return out
`)
	}
	if h.uses("tree") {
		b.WriteString(`def _katalab_tree(a):
    if not a or a[0] is None:
        return None
    root = TreeNode(a[0])
    queue, i = [root], 1
    while queue and i < len(a):
        node = queue.pop(0)
        if i < len(a) and a[i] is not None:
            node.left = TreeNode(a[i]); queue.append(node.left)
        i += 1
        if i < len(a) and a[i] is not None:
            node.right = TreeNode(a[i]); queue.append(node.right)
        i += 1
    return root
`)
	}
	conv := func(t, expr string) string {
		switch t {
		case "list":
			return "_katalab_list(" + expr + ")"
		case "tree":
			return "_katalab_tree(" + expr + ")"
		}
		return expr
	}
	for i, n := range h.cases {
		raw, _ := json.Marshal(h.args[i])
		lit, _ := json.Marshal(string(raw))
		b.WriteString("_katalab_a = _katalab_json.loads(" + string(lit) + ")\n")
		var call []string
		for k, p := range h.p.Params {
			expr := fmt.Sprintf("_katalab_a[%d]", k)
			if g, ok := h.args[i][k].(run.Gen); ok {
				expr = pyGen(g)
			}
			call = append(call, conv(p.Type, expr))
		}
		fmt.Fprintf(&b, "_katalab_c = [%s]\n_katalab_t = _katalab_time.perf_counter()\n", strings.Join(call, ", "))
		res := h.p.Function + "(*_katalab_c)"
		if h.p.Result.Type == "list" {
			res = "_katalab_from_list(" + res + ")"
		}
		fmt.Fprintf(&b, "_katalab_r = %s\n_katalab_ms = int((_katalab_time.perf_counter() - _katalab_t) * 1000)\n", res)
		fmt.Fprintf(&b, "print(%q + _katalab_json.dumps([%d, _katalab_r, _katalab_ms], separators=(',', ':')), flush=True)\n", h.marker, n)
	}
	return b.String()
}

// --- Go ---------------------------------------------------------------------

func goString(s string) string { return strconv.Quote(s) }

func (h harness) goValue(t string, v any) string {
	if g, ok := v.(run.Gen); ok {
		if g.Text > 0 {
			return fmt.Sprintf("katalabText(%d, %s, %d)", g.Text, goString(g.Alphabet), g.Seed)
		}
		return fmt.Sprintf("katalabInts(%d, %d, %d, %d)", g.Ints, g.Min, g.Max, g.Seed)
	}
	switch t {
	case "int":
		return num(v)
	case "bool":
		return strconv.FormatBool(boolean(v))
	case "string":
		return goString(str(v))
	case "int[]":
		return "[]int{" + strings.Join(list(v, num), ", ") + "}"
	case "string[]":
		return "[]string{" + strings.Join(list(v, func(x any) string { return goString(str(x)) }), ", ") + "}"
	case "int[][]":
		return "[][]int{" + strings.Join(list(v, func(x any) string { return "{" + strings.Join(list(x, num), ", ") + "}" }), ", ") + "}"
	case "list":
		return "katalabList([]int{" + strings.Join(list(v, num), ", ") + "})"
	case "tree":
		return "katalabTree([]*int{" + strings.Join(list(v, func(x any) string {
			if x == nil {
				return "nil"
			}
			return "katalabInt(" + num(x) + ")"
		}), ", ") + "})"
	}
	return "nil"
}

func (h harness) golang() string {
	var b strings.Builder
	b.WriteString("// KataLab's harness: it calls your function.\n\npackage main\n\nimport (\n\t\"encoding/json\"\n\t\"fmt\"\n\t\"time\"\n)\n\n")
	if h.generates() {
		b.WriteString(`func katalabNext(state *uint64) uint64 {
	*state += 0x9E3779B97F4A7C15
	z := *state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func katalabInts(n int, lo, hi int64, seed uint64) []int {
	out := make([]int, n)
	for i := range out {
		out[i] = int(lo + int64(katalabNext(&seed)%uint64(hi-lo+1)))
	}
	return out
}

func katalabText(n int, alphabet string, seed uint64) string {
	out := make([]byte, n)
	for i := range out {
		out[i] = alphabet[katalabNext(&seed)%uint64(len(alphabet))]
	}
	return string(out)
}

`)
	}
	if h.uses("list") {
		b.WriteString(`func katalabList(a []int) *ListNode {
	var head *ListNode
	for i := len(a) - 1; i >= 0; i-- {
		head = &ListNode{Val: a[i], Next: head}
	}
	return head
}

func katalabFromList(n *ListNode) []int {
	out := []int{}
	for n != nil && len(out) <= 100000 {
		out = append(out, n.Val)
		n = n.Next
	}
	return out
}

`)
	}
	if h.uses("tree") {
		b.WriteString(`func katalabInt(v int) *int { return &v }

func katalabTree(a []*int) *TreeNode {
	if len(a) == 0 || a[0] == nil {
		return nil
	}
	root := &TreeNode{Val: *a[0]}
	queue, i := []*TreeNode{root}, 1
	for len(queue) > 0 && i < len(a) {
		n := queue[0]
		queue = queue[1:]
		if i < len(a) && a[i] != nil {
			n.Left = &TreeNode{Val: *a[i]}
			queue = append(queue, n.Left)
		}
		i++
		if i < len(a) && a[i] != nil {
			n.Right = &TreeNode{Val: *a[i]}
			queue = append(queue, n.Right)
		}
		i++
	}
	return root
}

`)
	}
	fmt.Fprintf(&b, "func katalabOut(i int, r any, since time.Time) {\n\tms := time.Since(since).Milliseconds()\n\tb, err := json.Marshal([]any{i, r, ms})\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\tfmt.Println(%s + string(b))\n}\n\nfunc main() {\n", goString(h.marker))
	for i, n := range h.cases {
		var call []string
		for k, p := range h.p.Params {
			call = append(call, h.goValue(p.Type, h.args[i][k]))
		}
		var names []string
		for k, c := range call {
			fmt.Fprintf(&b, "\ta%d_%d := %s\n", i, k, c)
			names = append(names, fmt.Sprintf("a%d_%d", i, k))
		}
		res := camel(h.p.Function) + "(" + strings.Join(names, ", ") + ")"
		if h.p.Result.Type == "list" {
			res = "katalabFromList(" + res + ")"
		}
		fmt.Fprintf(&b, "\tt%d := time.Now()\n\tr%d := %s\n\tkatalabOut(%d, r%d, t%d)\n", i, i, res, n, i, i)
	}
	b.WriteString("}\n")
	return b.String()
}

// --- Rust -------------------------------------------------------------------

func rustString(s string) string {
	var b strings.Builder
	b.WriteByte('"')
	for _, r := range s {
		switch {
		case r == '"' || r == '\\':
			b.WriteByte('\\')
			b.WriteRune(r)
		case r == '\n':
			b.WriteString(`\n`)
		case r == '\t':
			b.WriteString(`\t`)
		case r == '\r':
			b.WriteString(`\r`)
		case r < 0x20 || r == 0x7f:
			fmt.Fprintf(&b, `\u{%x}`, r)
		default:
			b.WriteRune(r)
		}
	}
	b.WriteByte('"')
	return b.String()
}

func (h harness) rustValue(t string, v any) string {
	if g, ok := v.(run.Gen); ok {
		if g.Text > 0 {
			return fmt.Sprintf("katalab_text(%d, %s, %du64)", g.Text, rustString(g.Alphabet), g.Seed)
		}
		return fmt.Sprintf("katalab_ints(%d, %di64, %di64, %du64)", g.Ints, g.Min, g.Max, g.Seed)
	}
	ints := func(x any) string {
		a := list(x, num)
		if len(a) == 0 {
			return "Vec::<i64>::new()"
		}
		return "vec![" + strings.Join(a, "i64, ") + "i64]"
	}
	switch t {
	case "int":
		return num(v) + "i64"
	case "bool":
		return strconv.FormatBool(boolean(v))
	case "string":
		return "String::from(" + rustString(str(v)) + ")"
	case "int[]":
		return ints(v)
	case "string[]":
		a := list(v, func(x any) string { return "String::from(" + rustString(str(x)) + ")" })
		if len(a) == 0 {
			return "Vec::<String>::new()"
		}
		return "vec![" + strings.Join(a, ", ") + "]"
	case "int[][]":
		a := list(v, ints)
		if len(a) == 0 {
			return "Vec::<Vec<i64>>::new()"
		}
		return "vec![" + strings.Join(a, ", ") + "]"
	case "list":
		return "katalab_list(&" + ints(v) + ")"
	case "tree":
		a := list(v, func(x any) string {
			if x == nil {
				return "None"
			}
			return "Some(" + num(x) + "i64)"
		})
		return "katalab_tree(&[" + strings.Join(a, ", ") + "])"
	}
	return "()"
}

func (h harness) rust() string {
	var b strings.Builder
	b.WriteString("\n// --- KataLab's harness: it calls your function. ---\n")
	if h.generates() {
		b.WriteString(`fn katalab_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
#[allow(dead_code)]
fn katalab_ints(n: usize, lo: i64, hi: i64, mut seed: u64) -> Vec<i64> {
    let span = (hi - lo + 1) as u64;
    (0..n).map(|_| lo + (katalab_next(&mut seed) % span) as i64).collect()
}
#[allow(dead_code)]
fn katalab_text(n: usize, alphabet: &str, mut seed: u64) -> String {
    let a = alphabet.as_bytes();
    (0..n).map(|_| a[(katalab_next(&mut seed) % a.len() as u64) as usize] as char).collect()
}
`)
	}
	b.WriteString(`trait KatalabJson {
    fn katalab_json(&self) -> String;
}
impl KatalabJson for i64 {
    fn katalab_json(&self) -> String { self.to_string() }
}
impl KatalabJson for bool {
    fn katalab_json(&self) -> String { self.to_string() }
}
impl KatalabJson for String {
    fn katalab_json(&self) -> String {
        let mut out = String::from("\"");
        for c in self.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
}
impl<T: KatalabJson> KatalabJson for Vec<T> {
    fn katalab_json(&self) -> String {
        let parts: Vec<String> = self.iter().map(|x| x.katalab_json()).collect();
        format!("[{}]", parts.join(","))
    }
}
`)
	if h.uses("list") {
		b.WriteString(`fn katalab_list(a: &[i64]) -> Option<Box<ListNode>> {
    let mut head = None;
    for &v in a.iter().rev() {
        head = Some(Box::new(ListNode { val: v, next: head }));
    }
    head
}
fn katalab_from_list(mut node: Option<Box<ListNode>>) -> Vec<i64> {
    let mut out = Vec::new();
    while let Some(n) = node {
        if out.len() > 100_000 {
            break;
        }
        out.push(n.val);
        node = n.next;
    }
    out
}
`)
	}
	if h.uses("tree") {
		b.WriteString(`fn katalab_tree(a: &[Option<i64>]) -> Option<Box<TreeNode>> {
    fn build(a: &[Option<i64>], i: usize, children: &[usize]) -> Option<Box<TreeNode>> {
        let v = (*a.get(i)?)?;
        let left = children.get(2 * i).copied().filter(|&c| c != usize::MAX);
        let right = children.get(2 * i + 1).copied().filter(|&c| c != usize::MAX);
        Some(Box::new(TreeNode {
            val: v,
            left: left.and_then(|c| build(a, c, children)),
            right: right.and_then(|c| build(a, c, children)),
        }))
    }
    // children[2k] and children[2k+1] are the places of the children of place k.
    let mut children = vec![usize::MAX; 2 * a.len()];
    let mut next = 1;
    for (i, v) in a.iter().enumerate() {
        if v.is_none() {
            continue;
        }
        for side in 0..2 {
            if next < a.len() {
                children[2 * i + side] = next;
                next += 1;
            }
        }
    }
    build(a, 0, &children)
}
`)
	}
	b.WriteString("fn main() {\n")
	for i, n := range h.cases {
		var call []string
		for k, p := range h.p.Params {
			call = append(call, h.rustValue(p.Type, h.args[i][k]))
		}
		res := h.p.Function + "(" + strings.Join(call, ", ") + ")"
		if h.p.Result.Type == "list" {
			res = "katalab_from_list(" + res + ")"
		}
		b.WriteString("    {\n")
		for k, c := range call {
			fmt.Fprintf(&b, "        let a%d = %s;\n", k, c)
		}
		var names []string
		for k := range call {
			names = append(names, fmt.Sprintf("a%d", k))
		}
		res = strings.Replace(res, "("+strings.Join(call, ", ")+")", "("+strings.Join(names, ", ")+")", 1)
		fmt.Fprintf(&b, "        let t = std::time::Instant::now();\n        let r = %s;\n        let ms = t.elapsed().as_millis();\n", res)
		// The marker is part of the format string: as an argument, clippy
		// warns of a literal for every case, and its warnings count against
		// the limit of the output.
		lit := rustString(h.marker)
		lit = strings.NewReplacer("{", "{{", "}", "}}").Replace(lit[1 : len(lit)-1])
		fmt.Fprintf(&b, "        println!(\"%s[%d,{},{}]\", r.katalab_json(), ms);\n    }\n", lit, n)
	}
	b.WriteString("}\n")
	return b.String()
}

// --- C ----------------------------------------------------------------------

func cString(s string) string {
	var b strings.Builder
	b.WriteByte('"')
	for _, c := range []byte(s) {
		switch {
		case c == '"' || c == '\\':
			b.WriteByte('\\')
			b.WriteByte(c)
		case c == '\n':
			b.WriteString(`\n`)
		case c < 0x20 || c >= 0x7f:
			// Octal, so that no following letter is taken into the escape.
			fmt.Fprintf(&b, `\%03o`, c)
		default:
			b.WriteByte(c)
		}
	}
	b.WriteByte('"')
	return b.String()
}

// cppInt is a long long literal; the smallest one is written as an
// expression, as its digits alone do not fit and g++ warns.
func cppInt(v any) string {
	n := num(v)
	if n == "-9223372036854775808" {
		return "(-9223372036854775807LL - 1)"
	}
	return n + "LL"
}

func cInt(v any) string {
	n := num(v)
	if n == "-9223372036854775808" {
		return "INT64_MIN"
	}
	return "INT64_C(" + n + ")"
}

func (h harness) c() string {
	var b strings.Builder
	b.WriteString("\n/* --- KataLab's harness: it calls your function. --- */\n")
	b.WriteString(`#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>
const char *__asan_default_options(void);
const char *__asan_default_options(void) { return "detect_leaks=0"; }
#include <time.h>
static int64_t katalab_ms(const struct timespec *since) {
	struct timespec now;
	timespec_get(&now, TIME_UTC);
	return (int64_t)(now.tv_sec - since->tv_sec) * 1000 + (int64_t)(now.tv_nsec - since->tv_nsec) / 1000000;
}
`)
	if h.generates() {
		b.WriteString(`static uint64_t katalab_next(uint64_t *state) {
	*state += UINT64_C(0x9E3779B97F4A7C15);
	uint64_t z = *state;
	z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
	z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
	return z ^ (z >> 31);
}
`)
		if h.genKind(false) {
			b.WriteString(`static int64_t *katalab_ints(size_t n, int64_t lo, int64_t hi, uint64_t seed) {
	int64_t *out = malloc((n + 1) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	uint64_t span = (uint64_t)(hi - lo) + 1;
	for (size_t i = 0; i < n; i++) {
		out[i] = lo + (int64_t)(katalab_next(&seed) % span);
	}
	return out;
}
`)
		}
		if h.genKind(true) {
			b.WriteString(`static char *katalab_text(size_t n, const char *alphabet, uint64_t seed) {
	char *out = malloc(n + 1);
	if (out == NULL) {
		abort();
	}
	size_t len = strlen(alphabet);
	for (size_t i = 0; i < n; i++) {
		out[i] = alphabet[katalab_next(&seed) % len];
	}
	out[n] = '\0';
	return out;
}
`)
		}
	}
	if h.p.Result.Type == "string" || h.p.Result.Type == "string[]" {
		b.WriteString(`static void katalab_string(const char *s) {
	putchar('"');
	for (; s != NULL && *s != '\0'; s++) {
		unsigned char c = (unsigned char)*s;
		if (c == '"' || c == '\\') {
			printf("\\%c", c);
		} else if (c < 0x20) {
			printf("\\u%04x", (unsigned)c);
		} else {
			putchar(c);
		}
	}
	putchar('"');
}
`)
	}
	if slices.ContainsFunc(h.p.Params, func(p run.Param) bool { return p.Type == "list" }) {
		b.WriteString(`static struct ListNode *katalab_list(const int64_t *a, size_t n) {
	struct ListNode *head = NULL;
	for (size_t i = n; i > 0; i--) {
		struct ListNode *node = malloc(sizeof *node);
		if (node == NULL) {
			abort();
		}
		node->val = a[i - 1];
		node->next = head;
		head = node;
	}
	return head;
}
`)
	}
	if h.p.Result.Type == "list" {
		b.WriteString(`static void katalab_print_list(const struct ListNode *n) {
	putchar('[');
	for (size_t i = 0; n != NULL && i <= 100000; n = n->next, i++) {
		printf(i ? ",%lld" : "%lld", (long long)n->val);
	}
	putchar(']');
}
`)
	}
	if h.uses("tree") {
		b.WriteString(`static struct TreeNode *katalab_tree(const int64_t *v, const bool *present, size_t n) {
	if (n == 0 || !present[0]) {
		return NULL;
	}
	struct TreeNode **nodes = calloc(n, sizeof *nodes);
	if (nodes == NULL) {
		abort();
	}
	for (size_t i = 0; i < n; i++) {
		if (present[i]) {
			nodes[i] = calloc(1, sizeof **nodes);
			if (nodes[i] == NULL) {
				abort();
			}
			nodes[i]->val = v[i];
		}
	}
	size_t next = 1;
	for (size_t i = 0; i < n && next < n; i++) {
		if (nodes[i] == NULL) {
			continue;
		}
		nodes[i]->left = nodes[next++];
		if (next < n) {
			nodes[i]->right = nodes[next++];
		}
	}
	struct TreeNode *root = nodes[0];
	free(nodes);
	return root;
}
`)
	}
	b.WriteString("int main(void) {\n")
	for i, n := range h.cases {
		b.WriteString("\t{\n")
		var call []string
		for k, p := range h.p.Params {
			v := h.args[i][k]
			name := fmt.Sprintf("a%d", k)
			if g, ok := v.(run.Gen); ok {
				if g.Text > 0 {
					fmt.Fprintf(&b, "\t\tchar *%s = katalab_text(%d, %s, UINT64_C(%d));\n", name, g.Text, cString(g.Alphabet), g.Seed)
					call = append(call, name)
				} else {
					fmt.Fprintf(&b, "\t\tint64_t *%s = katalab_ints(%d, INT64_C(%d), INT64_C(%d), UINT64_C(%d));\n", name, g.Ints, g.Min, g.Max, g.Seed)
					call = append(call, name, fmt.Sprintf("%d", g.Ints))
				}
				continue
			}
			switch p.Type {
			case "int":
				call = append(call, cInt(v))
			case "bool":
				call = append(call, strconv.FormatBool(boolean(v)))
			case "string":
				call = append(call, cString(str(v)))
			case "int[]", "list":
				a := list(v, cInt)
				if len(a) == 0 {
					fmt.Fprintf(&b, "\t\tconst int64_t *%s = NULL;\n", name)
				} else {
					fmt.Fprintf(&b, "\t\tconst int64_t %s[] = {%s};\n", name, strings.Join(a, ", "))
				}
				if p.Type == "list" {
					call = append(call, fmt.Sprintf("katalab_list(%s, %d)", name, len(a)))
				} else {
					call = append(call, name, fmt.Sprintf("%d", len(a)))
				}
			case "string[]":
				a := list(v, func(x any) string { return cString(str(x)) })
				if len(a) == 0 {
					fmt.Fprintf(&b, "\t\tconst char *const *%s = NULL;\n", name)
				} else {
					fmt.Fprintf(&b, "\t\tconst char *const %s[] = {%s};\n", name, strings.Join(a, ", "))
				}
				call = append(call, name, fmt.Sprintf("%d", len(a)))
			case "int[][]":
				rows := list(v, func(x any) []string { return list(x, cInt) })
				cols := 1
				if len(rows) > 0 {
					cols = max(len(rows[0]), 1)
				}
				var lines []string
				for _, r := range rows {
					lines = append(lines, "{"+strings.Join(r, ", ")+"}")
				}
				if len(lines) == 0 {
					lines = []string{"{0}"}
				}
				fmt.Fprintf(&b, "\t\tint64_t %s[%d][%d] = {%s};\n", name, max(len(rows), 1), cols, strings.Join(lines, ", "))
				call = append(call, fmt.Sprintf("%d", len(rows)), fmt.Sprintf("%d", cols), name)
			case "tree":
				a, _ := v.([]any)
				vals, present := []string{}, []string{}
				for _, x := range a {
					vals = append(vals, cInt(x))
					present = append(present, strconv.FormatBool(x != nil))
					if x == nil {
						vals[len(vals)-1] = "0"
					}
				}
				if len(a) == 0 {
					call = append(call, "NULL")
				} else {
					fmt.Fprintf(&b, "\t\tconst int64_t %s_v[] = {%s};\n\t\tconst bool %s_p[] = {%s};\n", name, strings.Join(vals, ", "), name, strings.Join(present, ", "))
					call = append(call, fmt.Sprintf("katalab_tree(%s_v, %s_p, %d)", name, name, len(a)))
				}
			}
		}
		// The call is timed alone; printing comes after it.
		b.WriteString("\t\tstruct timespec t;\n\t\ttimespec_get(&t, TIME_UTC);\n")
		args := strings.Join(call, ", ")
		switch h.p.Result.Type {
		case "int":
			fmt.Fprintf(&b, "\t\tint64_t r = %s(%s);\n", h.p.Function, args)
		case "bool":
			fmt.Fprintf(&b, "\t\tbool r = %s(%s);\n", h.p.Function, args)
		case "string":
			fmt.Fprintf(&b, "\t\tchar *r = %s(%s);\n", h.p.Function, args)
		case "int[]":
			fmt.Fprintf(&b, "\t\tsize_t n = 0;\n\t\tint64_t *r = %s(%s);\n", h.p.Function, strings.Join(append(call, "&n"), ", "))
		case "string[]":
			fmt.Fprintf(&b, "\t\tsize_t n = 0;\n\t\tchar **r = %s(%s);\n", h.p.Function, strings.Join(append(call, "&n"), ", "))
		case "int[][]":
			fmt.Fprintf(&b, "\t\tsize_t rows = 0, cols = 0;\n\t\tint64_t *r = %s(%s);\n", h.p.Function, strings.Join(append(call, "&rows", "&cols"), ", "))
		case "list":
			fmt.Fprintf(&b, "\t\tstruct ListNode *r = %s(%s);\n", h.p.Function, args)
		}
		b.WriteString("\t\tint64_t ms = katalab_ms(&t);\n")
		fmt.Fprintf(&b, "\t\tprintf(\"%%s[%d,\", %s);\n", n, cString(h.marker))
		switch h.p.Result.Type {
		case "int":
			b.WriteString("\t\tprintf(\"%lld\", (long long)r);\n")
		case "bool":
			b.WriteString("\t\tfputs(r ? \"true\" : \"false\", stdout);\n")
		case "string":
			b.WriteString("\t\tkatalab_string(r);\n\t\tfree(r);\n")
		case "int[]":
			b.WriteString("\t\tputchar('[');\n\t\tfor (size_t i = 0; r != NULL && i < n; i++) {\n\t\t\tprintf(i ? \",%lld\" : \"%lld\", (long long)r[i]);\n\t\t}\n\t\tputchar(']');\n\t\tfree(r);\n")
		case "string[]":
			b.WriteString("\t\tputchar('[');\n\t\tfor (size_t i = 0; r != NULL && i < n; i++) {\n\t\t\tif (i > 0) {\n\t\t\t\tputchar(',');\n\t\t\t}\n\t\t\tkatalab_string(r[i]);\n\t\t\tfree(r[i]);\n\t\t}\n\t\tputchar(']');\n\t\tfree(r);\n")
		case "int[][]":
			b.WriteString("\t\tputchar('[');\n\t\tfor (size_t i = 0; r != NULL && i < rows; i++) {\n\t\t\tif (i > 0) {\n\t\t\t\tputchar(',');\n\t\t\t}\n\t\t\tputchar('[');\n\t\t\tfor (size_t j = 0; j < cols; j++) {\n\t\t\t\tprintf(j ? \",%lld\" : \"%lld\", (long long)r[i * cols + j]);\n\t\t\t}\n\t\t\tputchar(']');\n\t\t}\n\t\tputchar(']');\n\t\tfree(r);\n")
		case "list":
			b.WriteString("\t\tkatalab_print_list(r);\n")
		}
		b.WriteString("\t\tprintf(\",%lld]\\n\", (long long)ms);\n\t\tfflush(stdout);\n\t}\n")
	}
	b.WriteString("\treturn 0;\n}\n")
	return b.String()
}

func pyGen(g run.Gen) string {
	if g.Text > 0 {
		lit, _ := json.Marshal(g.Alphabet)
		return fmt.Sprintf("_katalab_text(%d, %s, %d)", g.Text, lit, g.Seed)
	}
	return fmt.Sprintf("_katalab_ints(%d, %d, %d, %d)", g.Ints, g.Min, g.Max, g.Seed)
}

// --- C++ --------------------------------------------------------------------

func (h harness) cppValue(t string, v any) string {
	if g, ok := v.(run.Gen); ok {
		if g.Text > 0 {
			return fmt.Sprintf("katalab_text(%d, %s, UINT64_C(%d))", g.Text, cString(g.Alphabet), g.Seed)
		}
		return fmt.Sprintf("katalab_ints(%d, %dLL, %dLL, UINT64_C(%d))", g.Ints, g.Min, g.Max, g.Seed)
	}
	ints := func(x any) string {
		return "std::vector<long long>{" + strings.Join(list(x, func(y any) string { return cppInt(y) }), ", ") + "}"
	}
	switch t {
	case "int":
		return cppInt(v)
	case "bool":
		return strconv.FormatBool(boolean(v))
	case "string":
		return "std::string(" + cString(str(v)) + ")"
	case "int[]":
		return ints(v)
	case "string[]":
		return "std::vector<std::string>{" + strings.Join(list(v, func(x any) string { return "std::string(" + cString(str(x)) + ")" }), ", ") + "}"
	case "int[][]":
		return "std::vector<std::vector<long long>>{" + strings.Join(list(v, ints), ", ") + "}"
	case "list":
		return "katalab_list(" + ints(v) + ")"
	case "tree":
		vals := list(v, func(x any) string {
			if x == nil {
				return "0LL"
			}
			return cppInt(x)
		})
		present := list(v, func(x any) string { return strconv.FormatBool(x != nil) })
		return "katalab_tree(std::vector<long long>{" + strings.Join(vals, ", ") + "}, std::vector<bool>{" + strings.Join(present, ", ") + "})"
	}
	return "{}"
}

func (h harness) cpp() string {
	var b strings.Builder
	b.WriteString(`
// --- KataLab's harness: it calls your function. ---
#include <chrono>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>
extern "C" const char *__asan_default_options();
extern "C" const char *__asan_default_options() { return "detect_leaks=0"; }
inline std::string katalab_json(long long v) { return std::to_string(v); }
inline std::string katalab_json(bool v) { return v ? "true" : "false"; }
inline std::string katalab_json(const std::string &s) {
	std::string out = "\"";
	for (unsigned char c : s) {
		if (c == '"' || c == '\\') {
			out += '\\';
			out += static_cast<char>(c);
		} else if (c < 0x20) {
			const char *hex = "0123456789abcdef";
			out += "\\u00";
			out += hex[c >> 4];
			out += hex[c & 15];
		} else {
			out += static_cast<char>(c);
		}
	}
	return out + "\"";
}
template <typename T> std::string katalab_json(const std::vector<T> &v) {
	std::string out = "[";
	for (std::size_t i = 0; i < v.size(); i++) {
		if (i > 0) {
			out += ",";
		}
		out += katalab_json(v[i]);
	}
	return out + "]";
}
`)
	if h.generates() {
		b.WriteString(`inline std::uint64_t katalab_next(std::uint64_t &state) {
	state += UINT64_C(0x9E3779B97F4A7C15);
	std::uint64_t z = state;
	z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
	z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
	return z ^ (z >> 31);
}
inline std::vector<long long> katalab_ints(std::size_t n, long long lo, long long hi, std::uint64_t seed) {
	std::vector<long long> out(n);
	std::uint64_t span = static_cast<std::uint64_t>(hi - lo) + 1;
	for (auto &x : out) {
		x = lo + static_cast<long long>(katalab_next(seed) % span);
	}
	return out;
}
inline std::string katalab_text(std::size_t n, const std::string &alphabet, std::uint64_t seed) {
	std::string out(n, ' ');
	for (auto &c : out) {
		c = alphabet[katalab_next(seed) % alphabet.size()];
	}
	return out;
}
`)
	}
	if h.uses("list") {
		b.WriteString(`inline ListNode *katalab_list(const std::vector<long long> &a) {
	ListNode *head = nullptr;
	for (std::size_t i = a.size(); i > 0; i--) {
		head = new ListNode{a[i - 1], head};
	}
	return head;
}
inline std::vector<long long> katalab_from_list(const ListNode *n) {
	std::vector<long long> out;
	for (; n != nullptr && out.size() <= 100000; n = n->next) {
		out.push_back(n->val);
	}
	return out;
}
`)
	}
	if h.uses("tree") {
		b.WriteString(`inline TreeNode *katalab_tree(const std::vector<long long> &v, const std::vector<bool> &present) {
	if (v.empty() || !present[0]) {
		return nullptr;
	}
	std::vector<TreeNode *> nodes(v.size(), nullptr);
	for (std::size_t i = 0; i < v.size(); i++) {
		if (present[i]) {
			nodes[i] = new TreeNode{v[i], nullptr, nullptr};
		}
	}
	std::size_t next = 1;
	for (std::size_t i = 0; i < v.size() && next < v.size(); i++) {
		if (nodes[i] == nullptr) {
			continue;
		}
		nodes[i]->left = nodes[next++];
		if (next < v.size()) {
			nodes[i]->right = nodes[next++];
		}
	}
	return nodes[0];
}
`)
	}
	b.WriteString("int main() {\n")
	for i, n := range h.cases {
		b.WriteString("\t{\n")
		var names []string
		for k, p := range h.p.Params {
			fmt.Fprintf(&b, "\t\tauto a%d = %s;\n", k, h.cppValue(p.Type, h.args[i][k]))
			names = append(names, fmt.Sprintf("a%d", k))
		}
		res := h.p.Function + "(" + strings.Join(names, ", ") + ")"
		if h.p.Result.Type == "list" {
			res = "katalab_from_list(" + res + ")"
		}
		b.WriteString("\t\tauto t = std::chrono::steady_clock::now();\n")
		fmt.Fprintf(&b, "\t\tauto r = %s;\n", res)
		b.WriteString("\t\tlong long ms = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now() - t).count();\n")
		fmt.Fprintf(&b, "\t\tstd::cout << %s << \"[%d,\" << katalab_json(r) << \",\" << ms << \"]\" << std::endl;\n\t}\n", cString(h.marker), n)
	}
	b.WriteString("\treturn 0;\n}\n")
	return b.String()
}
