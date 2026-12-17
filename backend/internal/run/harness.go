package run

import (
	"bytes"
	"encoding/json"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"unicode"
)

// Problem is how a problem of the algorithms course is checked (spec 009):
// one function, called by a harness for every case.
type Problem struct {
	// Function in snake_case; Go gets it in camelCase.
	Function string
	Params   []Param
	Result   Param
	// AnyOrder: a list result may come in any order.
	AnyOrder bool
	Cases    []Case
}

// Param is an argument or the result: its name and one of the types int,
// bool, string, int[], string[], int[][], list, tree.
type Param struct{ Name, Type string }

// Case is one test, as JSON.
type Case struct {
	Args              []json.RawMessage
	Expected          json.RawMessage
	Example, Showable bool
}

// harnessed is a program ready for the runner: the learner's text with the
// harness, and files beside it.
type harnessed struct {
	source string
	files  map[string]string
}

// value is a JSON value read with numbers kept as text.
func value(raw json.RawMessage) (any, error) {
	d := json.NewDecoder(bytes.NewReader(raw))
	d.UseNumber()
	var v any
	err := d.Decode(&v)
	return v, err
}

// compose puts the harness of a language around the learner's source. The
// harness calls the function for the cases given and prints each result as
// one line: marker, then [index, result] as JSON.
func compose(language, source string, p Problem, cases []int, marker string) (harnessed, error) {
	args := make([][]any, len(cases))
	for i, n := range cases {
		c := p.Cases[n]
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
	case "c":
		return harnessed{source: source + h.c()}, nil
	}
	return harnessed{}, fmt.Errorf("no harness for %q", language)
}

type harness struct {
	p      Problem
	cases  []int
	args   [][]any
	marker string
}

func (h harness) uses(t string) bool {
	return h.p.Result.Type == t || slices.ContainsFunc(h.p.Params, func(p Param) bool { return p.Type == t })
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
	b.WriteString("import json as _katalab_json\n")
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
			call = append(call, conv(p.Type, fmt.Sprintf("_katalab_a[%d]", k)))
		}
		res := h.p.Function + "(" + strings.Join(call, ", ") + ")"
		if h.p.Result.Type == "list" {
			res = "_katalab_from_list(" + res + ")"
		}
		fmt.Fprintf(&b, "print(%q + _katalab_json.dumps([%d, %s], separators=(',', ':')), flush=True)\n", h.marker, n, res)
	}
	return b.String()
}

// --- Go ---------------------------------------------------------------------

func goString(s string) string { return strconv.Quote(s) }

func (h harness) goValue(t string, v any) string {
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
	b.WriteString("// KataLab's harness: it calls your function.\n\npackage main\n\nimport (\n\t\"encoding/json\"\n\t\"fmt\"\n)\n\n")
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
	fmt.Fprintf(&b, "func katalabOut(i int, r any) {\n\tb, err := json.Marshal([]any{i, r})\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\tfmt.Println(%s + string(b))\n}\n\nfunc main() {\n", goString(h.marker))
	for i, n := range h.cases {
		var call []string
		for k, p := range h.p.Params {
			call = append(call, h.goValue(p.Type, h.args[i][k]))
		}
		res := camel(h.p.Function) + "(" + strings.Join(call, ", ") + ")"
		if h.p.Result.Type == "list" {
			res = "katalabFromList(" + res + ")"
		}
		fmt.Fprintf(&b, "\tkatalabOut(%d, %s)\n", n, res)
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
		fmt.Fprintf(&b, "    println!(\"{}[%d,{}]\", %s, %s.katalab_json());\n", n, rustString(h.marker), res)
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
`)
	if h.p.Result.Type == "string" {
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
	if slices.ContainsFunc(h.p.Params, func(p Param) bool { return p.Type == "list" }) {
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
		fmt.Fprintf(&b, "\t\tprintf(\"%%s[%d,\", %s);\n", n, cString(h.marker))
		switch h.p.Result.Type {
		case "int":
			fmt.Fprintf(&b, "\t\tprintf(\"%%lld\", (long long)%s(%s));\n", h.p.Function, strings.Join(call, ", "))
		case "bool":
			fmt.Fprintf(&b, "\t\tfputs(%s(%s) ? \"true\" : \"false\", stdout);\n", h.p.Function, strings.Join(call, ", "))
		case "string":
			fmt.Fprintf(&b, "\t\tchar *r = %s(%s);\n\t\tkatalab_string(r);\n\t\tfree(r);\n", h.p.Function, strings.Join(call, ", "))
		case "int[]":
			fmt.Fprintf(&b, "\t\tsize_t n = 0;\n\t\tint64_t *r = %s(%s);\n", h.p.Function, strings.Join(append(call, "&n"), ", "))
			b.WriteString("\t\tputchar('[');\n\t\tfor (size_t i = 0; r != NULL && i < n; i++) {\n\t\t\tprintf(i ? \",%lld\" : \"%lld\", (long long)r[i]);\n\t\t}\n\t\tputchar(']');\n\t\tfree(r);\n")
		case "list":
			fmt.Fprintf(&b, "\t\tkatalab_print_list(%s(%s));\n", h.p.Function, strings.Join(call, ", "))
		}
		b.WriteString("\t\tputs(\"]\");\n\t\tfflush(stdout);\n\t}\n")
	}
	b.WriteString("\treturn 0;\n}\n")
	return b.String()
}

// --- Reading what came back ------------------------------------------------

// returned is what the harness printed: the result of each case, and what
// the learner's program printed besides.
type returned struct {
	results map[int]json.RawMessage
	printed string
}

// read takes the lines behind the marker out of the output.
func read(output, marker string) returned {
	r := returned{results: map[int]json.RawMessage{}}
	var other []string
	for _, line := range strings.Split(output, "\n") {
		at := strings.Index(line, marker)
		if at < 0 {
			other = append(other, line)
			continue
		}
		if at > 0 {
			other = append(other, line[:at])
		}
		var pair []json.RawMessage
		if json.Unmarshal([]byte(strings.TrimSpace(line[at+len(marker):])), &pair) != nil || len(pair) != 2 {
			continue
		}
		var n int
		if json.Unmarshal(pair[0], &n) == nil {
			r.results[n] = pair[1]
		}
	}
	r.printed = strings.TrimRight(strings.Join(other, "\n"), "\n")
	return r
}

// same compares a result with the expected one: numbers by value, null as
// an empty list for lists, and in any order if the problem allows it.
func same(got, want json.RawMessage, resultType string, anyOrder bool) bool {
	g, err1 := value(got)
	w, err2 := value(want)
	if err1 != nil || err2 != nil {
		return false
	}
	listy := strings.HasSuffix(resultType, "[]") || resultType == "list"
	if listy {
		if g == nil {
			g = []any{}
		}
		if w == nil {
			w = []any{}
		}
	}
	if anyOrder {
		g, w = sorted(g), sorted(w)
	}
	return canonical(g) == canonical(w)
}

func sorted(v any) any {
	a, ok := v.([]any)
	if !ok {
		return v
	}
	keys := make([]string, len(a))
	for i, x := range a {
		keys[i] = canonical(sorted(x))
	}
	slices.Sort(keys)
	out := make([]any, len(keys))
	for i, k := range keys {
		out[i] = json.RawMessage(k)
	}
	return out
}

// canonical writes a value so that equal values are equal text.
func canonical(v any) string {
	switch x := v.(type) {
	case json.Number:
		if i, err := strconv.ParseInt(x.String(), 10, 64); err == nil {
			return strconv.FormatInt(i, 10)
		}
		return x.String()
	case json.RawMessage:
		return string(x)
	case []any:
		parts := make([]string, len(x))
		for i, e := range x {
			parts[i] = canonical(e)
		}
		return "[" + strings.Join(parts, ",") + "]"
	}
	b, _ := json.Marshal(v)
	return string(b)
}

// Harnessed returns the source and the files that check cases of a problem,
// for tests that run them on a runner of their own.
func Harnessed(language, source string, p Problem, cases []int, marker string) (string, map[string]string, error) {
	h, err := compose(language, source, p, cases, marker)
	return h.source, h.files, err
}

// Judged is the verdict of a problem from what a runner answered.
func Judged(p Problem, cases []int, res Result, marker string, submit bool) Result {
	return judge(p, cases, res, marker, submit)
}
