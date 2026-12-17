package rpc_test

// The harnesses of spec 009 on the runner. They are here and not in package
// run so that they never run beside the hostile programs, which count the
// sandboxes that are left.

import (
	"context"
	"encoding/json"
	"os"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	krun "katalab/internal/run"
	"katalab/internal/run/catalogue"
	"katalab/internal/run/harness"
	runrpc "katalab/internal/run/rpc"
	"katalab/problems"
)

func raw(s string) json.RawMessage { return json.RawMessage(s) }

// judge composes, runs and judges a problem, without a line or a service.
func judge(ctx context.Context, r krun.Runner, e krun.Exercise, source string, cases []int) (krun.Result, error) {
	src, files, err := harness.Writer{}.Compose(e.Language, source, *e.Problem, cases, "KATALAB-test")
	if err != nil {
		return krun.Result{}, err
	}
	job := e
	job.Files = files
	res, err := r.Check(ctx, krun.Job{Exercise: job, Source: src})
	if err != nil {
		return krun.Result{}, err
	}
	return krun.Judged(*e.Problem, e.Language, cases, res, "KATALAB-test", true), nil
}

// Every type through every harness, on the runner.
var everything = krun.Problem{
	Function: "combine",
	Params: []krun.Param{
		{Name: "nums", Type: "int[]"}, {Name: "words", Type: "string[]"}, {Name: "grid", Type: "int[][]"}, {Name: "flag", Type: "bool"}, {Name: "text", Type: "string"}, {Name: "k", Type: "int"},
	},
	Result: krun.Param{Type: "int[]"},
	Cases: []krun.Case{
		{Args: []json.RawMessage{raw("[1,2,3]"), raw(`["a","b"]`), raw("[[7,8],[9,10]]"), raw("true"), raw(`"héllo \"x\"\n"`), raw("-4")}, Expected: raw("[2,2,7,1,11]")},
		{Args: []json.RawMessage{raw("[]"), raw("[]"), raw("[]"), raw("false"), raw(`""`), raw("9223372036854775807")}, Expected: raw("[9223372036854775807,0,-1,0,0]")},
		{Args: []json.RawMessage{raw("[]"), raw("[]"), raw("[]"), raw("false"), raw(`""`), raw("-9223372036854775808")}, Expected: raw("[-9223372036854775808,0,-1,0,0]")},
	},
}

var combine = map[string]string{
	"cpp": `#include <string>
#include <vector>

std::vector<long long> combine(std::vector<long long> nums, std::vector<std::string> words, std::vector<std::vector<long long>> grid, bool flag,
                               std::string text, long long k) {
	long long s = k;
	for (long long n : nums) {
		s += n;
	}
	return {s, static_cast<long long>(words.size()), grid.empty() ? -1 : grid[0][0], flag ? 1 : 0, static_cast<long long>(text.size())};
}
`,
	"python": `def combine(nums, words, grid, flag, text, k):
    print("debugging")
    return [sum(nums) + k, len(words), grid[0][0] if grid else -1, 1 if flag else 0, len(text.encode())]
`,
	"go": `package main

func combine(nums []int, words []string, grid [][]int, flag bool, text string, k int) []int {
	s := k
	for _, n := range nums {
		s += n
	}
	g := -1
	if len(grid) > 0 {
		g = grid[0][0]
	}
	f := 0
	if flag {
		f = 1
	}
	return []int{s, len(words), g, f, len(text)}
}
`,
	"rust": `fn combine(nums: Vec<i64>, words: Vec<String>, grid: Vec<Vec<i64>>, flag: bool, text: String, k: i64) -> Vec<i64> {
    let g = grid.first().map_or(-1, |r| r[0]);
    vec![nums.iter().sum::<i64>() + k, words.len() as i64, g, i64::from(flag), text.len() as i64]
}
`,
	"c": `#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

int64_t *combine(const int64_t *nums, size_t nums_len, const char *const *words, size_t words_len,
                 size_t grid_rows, size_t grid_cols, int64_t grid[grid_rows][grid_cols], bool flag, const char *text, int64_t k,
                 size_t *out_len) {
	int64_t *r = malloc(5 * sizeof *r);
	if (r == NULL) {
		return NULL;
	}
	int64_t s = k;
	for (size_t i = 0; i < nums_len; i++) {
		s += nums[i];
	}
	(void)words;
	r[0] = s;
	r[1] = (int64_t)words_len;
	r[2] = grid_rows > 0 ? grid[0][0] : -1;
	r[3] = flag ? 1 : 0;
	r[4] = (int64_t)strlen(text);
	*out_len = 5;
	return r;
}
`,
}

// Lists and trees: the values of the list, then the tree in preorder.
var walking = krun.Problem{
	Function: "walk",
	Params:   []krun.Param{{Name: "head", Type: "list"}, {Name: "root", Type: "tree"}},
	Result:   krun.Param{Type: "list"},
	Cases: []krun.Case{
		{Args: []json.RawMessage{raw("[1,2]"), raw("[5,3,8,null,4]")}, Expected: raw("[1,2,5,3,4,8]")},
		{Args: []json.RawMessage{raw("[]"), raw("[]")}, Expected: raw("[]")},
	},
}

var walk = map[string]string{
	"cpp": `#include <vector>

struct ListNode {
	long long val;
	ListNode *next;
};

struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

static void pre(const TreeNode *n, std::vector<long long> &out) {
	if (n != nullptr) {
		out.push_back(n->val);
		pre(n->left, out);
		pre(n->right, out);
	}
}

ListNode *walk(ListNode *head, TreeNode *root) {
	std::vector<long long> out;
	for (; head != nullptr; head = head->next) {
		out.push_back(head->val);
	}
	pre(root, out);
	ListNode *first = nullptr;
	for (auto it = out.rbegin(); it != out.rend(); ++it) {
		first = new ListNode{*it, first};
	}
	return first;
}
`,
	"python": `class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next

class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def walk(head, root):
    out = []
    while head:
        out.append(head.val); head = head.next
    def pre(n):
        if n:
            out.append(n.val); pre(n.left); pre(n.right)
    pre(root)
    first = None
    for v in reversed(out):
        first = ListNode(v, first)
    return first
`,
	"go": `package main

type ListNode struct {
	Val  int
	Next *ListNode
}

type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

func walk(head *ListNode, root *TreeNode) *ListNode {
	var out []int
	for ; head != nil; head = head.Next {
		out = append(out, head.Val)
	}
	var pre func(*TreeNode)
	pre = func(n *TreeNode) {
		if n != nil {
			out = append(out, n.Val)
			pre(n.Left)
			pre(n.Right)
		}
	}
	pre(root)
	var first *ListNode
	for i := len(out) - 1; i >= 0; i-- {
		first = &ListNode{out[i], first}
	}
	return first
}
`,
	"rust": `pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn walk(head: Option<Box<ListNode>>, root: Option<Box<TreeNode>>) -> Option<Box<ListNode>> {
    let mut out = vec![];
    let mut node = head;
    while let Some(n) = node {
        out.push(n.val);
        node = n.next;
    }
    fn pre(n: &Option<Box<TreeNode>>, out: &mut Vec<i64>) {
        if let Some(n) = n {
            out.push(n.val);
            pre(&n.left, out);
            pre(&n.right, out);
        }
    }
    pre(&root, &mut out);
    let mut first = None;
    for v in out.into_iter().rev() {
        first = Some(Box::new(ListNode { val: v, next: first }));
    }
    first
}
`,
	"c": `#include <stdint.h>
#include <stdlib.h>

struct ListNode {
	int64_t val;
	struct ListNode *next;
};

struct TreeNode {
	int64_t val;
	struct TreeNode *left;
	struct TreeNode *right;
};

static struct ListNode *tail;

static void push(struct ListNode **first, int64_t v) {
	struct ListNode *n = malloc(sizeof *n);
	if (n == NULL) {
		abort();
	}
	n->val = v;
	n->next = NULL;
	if (*first == NULL) {
		*first = n;
	} else {
		tail->next = n;
	}
	tail = n;
}

static void pre(const struct TreeNode *n, struct ListNode **first) {
	if (n != NULL) {
		push(first, n->val);
		pre(n->left, first);
		pre(n->right, first);
	}
}

struct ListNode *walk(struct ListNode *head, struct TreeNode *root) {
	struct ListNode *first = NULL;
	for (; head != NULL; head = head->next) {
		push(&first, head->val);
	}
	pre(root, &first);
	return first;
}
`,
}

// Results that are lists of texts or grids: the words backwards, and the
// grid turned on its side.
var turning = krun.Problem{
	Function: "turn",
	Params:   []krun.Param{{Name: "words", Type: "string[]"}, {Name: "grid", Type: "int[][]"}},
	Result:   krun.Param{Type: "string[]"},
	Cases: []krun.Case{
		{Args: []json.RawMessage{raw(`["a","b\"c"]`), raw("[[1]]")}, Expected: raw(`["b\"c","a"]`)},
		{Args: []json.RawMessage{raw("[]"), raw("[]")}, Expected: raw("[]")},
	},
}

var turn = map[string]string{
	"cpp": `#include <string>
#include <vector>

std::vector<std::string> turn(std::vector<std::string> words, std::vector<std::vector<long long>> grid) {
	(void)grid;
	return {words.rbegin(), words.rend()};
}
`,
	"python": `def turn(words, grid):
    return words[::-1]
`,
	"go": `package main

import "slices"

func turn(words []string, grid [][]int) []string {
	slices.Reverse(words)
	return words
}
`,
	"rust": `fn turn(words: Vec<String>, _grid: Vec<Vec<i64>>) -> Vec<String> {
    words.into_iter().rev().collect()
}
`,
	"c": `#include <stdint.h>
#include <stdlib.h>
#include <string.h>

char **turn(const char *const *words, size_t words_len, size_t grid_rows, size_t grid_cols, int64_t grid[grid_rows][grid_cols],
            size_t *out_len) {
	(void)grid;
	char **r = malloc((words_len + 1) * sizeof *r);
	if (r == NULL) {
		abort();
	}
	for (size_t i = 0; i < words_len; i++) {
		r[i] = strdup(words[words_len - 1 - i]);
	}
	*out_len = words_len;
	return r;
}
`,
}

var transposing = krun.Problem{
	Function: "transpose",
	Params:   []krun.Param{{Name: "grid", Type: "int[][]"}},
	Result:   krun.Param{Type: "int[][]"},
	Cases: []krun.Case{
		{Args: []json.RawMessage{raw("[[1,2,3],[4,5,6]]")}, Expected: raw("[[1,4],[2,5],[3,6]]")},
		{Args: []json.RawMessage{raw("[]")}, Expected: raw("[]")},
	},
}

var transpose = map[string]string{
	"cpp": `#include <vector>

std::vector<std::vector<long long>> transpose(std::vector<std::vector<long long>> grid) {
	if (grid.empty()) {
		return {};
	}
	std::vector<std::vector<long long>> out(grid[0].size(), std::vector<long long>(grid.size()));
	for (std::size_t i = 0; i < grid.size(); i++) {
		for (std::size_t j = 0; j < grid[0].size(); j++) {
			out[j][i] = grid[i][j];
		}
	}
	return out;
}
`,
	"python": `def transpose(grid):
    return [list(r) for r in zip(*grid)]
`,
	"go": `package main

func transpose(grid [][]int) [][]int {
	if len(grid) == 0 {
		return nil
	}
	out := make([][]int, len(grid[0]))
	for j := range out {
		for i := range grid {
			out[j] = append(out[j], grid[i][j])
		}
	}
	return out
}
`,
	"rust": `fn transpose(grid: Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    let cols = grid.first().map_or(0, |r| r.len());
    (0..cols).map(|j| grid.iter().map(|r| r[j]).collect()).collect()
}
`,
	"c": `#include <stdint.h>
#include <stdlib.h>

int64_t *transpose(size_t grid_rows, size_t grid_cols, int64_t grid[grid_rows][grid_cols], size_t *out_rows, size_t *out_cols) {
	int64_t *r = malloc((grid_rows * grid_cols + 1) * sizeof *r);
	if (r == NULL) {
		abort();
	}
	for (size_t i = 0; i < grid_rows; i++) {
		for (size_t j = 0; j < grid_cols; j++) {
			r[j * grid_rows + i] = grid[i][j];
		}
	}
	*out_rows = grid_rows ? grid_cols : 0;
	*out_cols = grid_rows;
	return r;
}
`,
}

func problemRunner(t *testing.T) krun.Runner {
	t.Helper()
	url, token := os.Getenv("KATALAB_TEST_RUNNER_URL"), os.Getenv("KATALAB_TEST_RUNNER_TOKEN")
	if url == "" {
		url = "http://localhost:8821"
	}
	if token == "" {
		token = "development-only-runner-token-0000"
	}
	r := runrpc.NewRunner(url, token)
	ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
	defer cancel()
	if s, err := r.Status(ctx); err != nil || !s.Ready {
		if os.Getenv("KATALAB_TEST_REQUIRE_RUNNER") == "1" {
			t.Fatalf("no runner: %v", err)
		}
		t.Skip("no runner")
	}
	return r
}

func TestHarnesses(t *testing.T) {
	r := problemRunner(t)
	for _, c := range []struct {
		p       krun.Problem
		sources map[string]string
	}{{everything, combine}, {walking, walk}, {turning, turn}, {transposing, transpose}} {
		for language, source := range c.sources {
			t.Run(c.p.Function+" in "+language, func(t *testing.T) {
				cases := []int{0, 1}
				if len(c.p.Cases) > 2 {
					cases = append(cases, 2)
				}
				src, files, err := harness.Writer{}.Compose(language, source, c.p, cases, "KATALAB-7f3a")
				if err != nil {
					t.Fatal(err)
				}
				res, err := r.Check(t.Context(), krun.Job{Exercise: krun.Exercise{Language: language, Files: files}, Source: src})
				if err != nil {
					t.Fatal(err)
				}
				out := res.Steps[len(res.Steps)-1].Output
				if res.Verdict != krun.Solved {
					t.Fatalf("%s\n%s\n%s", res.Verdict, out, src)
				}
				judged := krun.Judged(c.p, language, cases, res, "KATALAB-7f3a", false)
				if judged.Verdict != krun.Solved || judged.Passed != len(cases) {
					t.Errorf("%s, %d passed: %+v", judged.Verdict, judged.Passed, judged.Cases)
				}
				if language == "python" && c.p.Function == "combine" && !strings.Contains(judged.Steps[len(judged.Steps)-1].Output, "debugging") {
					t.Errorf("printed: %q", judged.Steps[len(judged.Steps)-1].Output)
				}
			})
		}
	}
}

// FR-004: for every problem and language, the reference solution passes
// every case and the starter does not. KATALAB_TEST_PROBLEMS, a list of ids
// separated by commas, checks only those, while problems are written.
func TestProblems(t *testing.T) {
	r := problemRunner(t)
	course, all := problems.Load()
	c := catalogue.Embedded()
	only := strings.Split(os.Getenv("KATALAB_TEST_PROBLEMS"), ",")
	var wg sync.WaitGroup
	places := make(chan struct{}, 4)
	for _, pt := range course.Patterns {
		for _, id := range pt.Problems {
			if only[0] != "" && !slices.Contains(only, id) {
				continue
			}
			for _, lang := range all[id].Langs {
				l := struct{ ID string }{lang}
				e, ok := c.Exercise(catalogue.ProblemExercise(course.ID, id, l.ID))
				if !ok {
					t.Fatalf("%s in %s is not in the catalogue", id, l.ID)
				}
				var cases []int
				for i := range e.Problem.Cases {
					cases = append(cases, i)
				}
				kinds := []string{"solution", "starter"}
				if all[id].Naive[l.ID] != "" {
					kinds = append(kinds, "naive")
				}
				for _, which := range kinds {
					source := all[id].Solution[l.ID]
					switch which {
					case "starter":
						source = all[id].Starter[l.ID]
					case "naive":
						source = all[id].Naive[l.ID]
					}
					wg.Go(func() {
						places <- struct{}{}
						defer func() { <-places }()
						res, err := judge(t.Context(), r, e, source, cases)
						switch {
						case err != nil:
							t.Errorf("%s %s in %s: %v", id, which, l.ID, err)
						case which == "solution" && (res.Verdict != krun.Solved || res.Passed != res.Total):
							t.Errorf("%s solution in %s: %s, %d of %d\n%s", id, l.ID, res.Verdict, res.Passed, res.Total, output(res))
						case which == "solution":
							// The time of the large cases, to set the limits (FR-010).
							for _, c := range res.Cases {
								if c.Size != "" {
									t.Logf("measured %s %s: %d ms", id, l.ID, c.Ms)
								}
							}
						case which == "naive" && res.Verdict != krun.TooSlow:
							// FR-004: a naive solution is right, but too slow.
							t.Errorf("%s naive in %s: %s, %d of %d, want too slow", id, l.ID, res.Verdict, res.Passed, res.Total)
						case which == "naive":
						case which == "starter" && res.Verdict == krun.Solved:
							t.Errorf("%s starter in %s passes", id, l.ID)
						case which == "starter" && res.Verdict != krun.WrongAnswer && res.Verdict != "program_failed":
							t.Errorf("%s starter in %s: %s, it should compile\n%s", id, l.ID, res.Verdict, output(res))
						}
					})
				}
			}
		}
	}
	wg.Wait()
}

func output(res krun.Result) string {
	var s string
	for _, st := range res.Steps {
		s += st.Output + "\n"
	}
	return s
}
