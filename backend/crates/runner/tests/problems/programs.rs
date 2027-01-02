//! What the harnesses of spec 009 are tried with: small problems, and a solution of each in
//! every language.

/// A problem as it stands in problem.json and tests.json.
pub struct Tried {
    pub problem: &'static str,
    pub cases: &'static str,
    /// By language.
    pub solutions: &'static [(&'static str, &'static str)],
}

/// Every type through every harness.
pub const COMBINE: Tried = Tried {
    problem: r#"{"function": "combine", "params": [
            {"name": "nums", "type": "int[]"}, {"name": "words", "type": "string[]"}, {"name": "grid", "type": "int[][]"}, {"name": "flag", "type": "bool"}, {"name": "text", "type": "string"}, {"name": "k", "type": "int"}
        ], "result": {"type": "int[]"}}"#,
    cases: r#"[{"args": [[1,2,3], ["a","b"], [[7,8],[9,10]], true, "héllo \"x\"\n", -4], "expected": [2,2,7,1,11]},
        {"args": [[], [], [], false, "", 9223372036854775807], "expected": [9223372036854775807,0,-1,0,0]},
        {"args": [[], [], [], false, "", -9223372036854775808], "expected": [-9223372036854775808,0,-1,0,0]}]"#,
    solutions: &[
        (
            "cpp",
            r#"#include <string>
#include <vector>

std::vector<long long> combine(std::vector<long long> nums, std::vector<std::string> words, std::vector<std::vector<long long>> grid, bool flag,
                               std::string text, long long k) {
	long long s = k;
	for (long long n : nums) {
		s += n;
	}
	return {s, static_cast<long long>(words.size()), grid.empty() ? -1 : grid[0][0], flag ? 1 : 0, static_cast<long long>(text.size())};
}
"#,
        ),
        (
            "python",
            r#"def combine(nums, words, grid, flag, text, k):
    print("debugging")
    return [sum(nums) + k, len(words), grid[0][0] if grid else -1, 1 if flag else 0, len(text.encode())]
"#,
        ),
        (
            "go",
            r#"package main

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
"#,
        ),
        (
            "rust",
            r#"fn combine(nums: Vec<i64>, words: Vec<String>, grid: Vec<Vec<i64>>, flag: bool, text: String, k: i64) -> Vec<i64> {
    let g = grid.first().map_or(-1, |r| r[0]);
    vec![nums.iter().sum::<i64>() + k, words.len() as i64, g, i64::from(flag), text.len() as i64]
}
"#,
        ),
        (
            "c",
            r#"#include <stdbool.h>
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
"#,
        ),
    ],
};

/// Lists and trees: the values of the list, then the tree in preorder.
pub const WALK: Tried = Tried {
    problem: r#"{"function": "walk", "params": [{"name": "head", "type": "list"}, {"name": "root", "type": "tree"}], "result": {"type": "list"}}"#,
    cases: r#"[{"args": [[1,2], [5,3,8,null,4]], "expected": [1,2,5,3,4,8]},
        {"args": [[], []], "expected": []}]"#,
    solutions: &[
        (
            "cpp",
            r#"#include <vector>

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
"#,
        ),
        (
            "python",
            r#"class ListNode:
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
"#,
        ),
        (
            "go",
            r#"package main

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
"#,
        ),
        (
            "rust",
            r#"pub struct ListNode {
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
"#,
        ),
        (
            "c",
            r#"#include <stdint.h>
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
"#,
        ),
    ],
};

/// Results that are lists of texts or grids: the words backwards, and the grid turned on
/// its side.
pub const TURN: Tried = Tried {
    problem: r#"{"function": "turn", "params": [{"name": "words", "type": "string[]"}, {"name": "grid", "type": "int[][]"}], "result": {"type": "string[]"}}"#,
    cases: r#"[{"args": [["a","b\"c"], [[1]]], "expected": ["b\"c","a"]},
        {"args": [[], []], "expected": []}]"#,
    solutions: &[
        (
            "cpp",
            r#"#include <string>
#include <vector>

std::vector<std::string> turn(std::vector<std::string> words, std::vector<std::vector<long long>> grid) {
	(void)grid;
	return {words.rbegin(), words.rend()};
}
"#,
        ),
        (
            "python",
            r#"def turn(words, grid):
    return words[::-1]
"#,
        ),
        (
            "go",
            r#"package main

import "slices"

func turn(words []string, grid [][]int) []string {
	slices.Reverse(words)
	return words
}
"#,
        ),
        (
            "rust",
            r#"fn turn(words: Vec<String>, _grid: Vec<Vec<i64>>) -> Vec<String> {
    words.into_iter().rev().collect()
}
"#,
        ),
        (
            "c",
            r#"#include <stdint.h>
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
"#,
        ),
    ],
};

pub const TRANSPOSE: Tried = Tried {
    problem: r#"{"function": "transpose", "params": [{"name": "grid", "type": "int[][]"}], "result": {"type": "int[][]"}}"#,
    cases: r#"[{"args": [[[1,2,3],[4,5,6]]], "expected": [[1,4],[2,5],[3,6]]},
        {"args": [[]], "expected": []}]"#,
    solutions: &[
        (
            "cpp",
            r#"#include <vector>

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
"#,
        ),
        (
            "python",
            r#"def transpose(grid):
    return [list(r) for r in zip(*grid)]
"#,
        ),
        (
            "go",
            r#"package main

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
"#,
        ),
        (
            "rust",
            r#"fn transpose(grid: Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    let cols = grid.first().map_or(0, |r| r.len());
    (0..cols).map(|j| grid.iter().map(|r| r[j]).collect()).collect()
}
"#,
        ),
        (
            "c",
            r#"#include <stdint.h>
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
"#,
        ),
    ],
};
