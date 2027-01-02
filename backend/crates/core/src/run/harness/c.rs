//! The harness in C.

use super::{Arg, Json, Program, Type, c_string, joined};

const HEAD: &str = r#"#include <stdint.h>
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
"#;

const MAKE: &str = "static uint64_t katalab_next(uint64_t *state) {
	*state += UINT64_C(0x9E3779B97F4A7C15);
	uint64_t z = *state;
	z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
	z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
	return z ^ (z >> 31);
}
";

const MAKE_INTS: &str =
    "static int64_t *katalab_ints(size_t n, int64_t lo, int64_t hi, uint64_t seed) {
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
";

const MAKE_TEXT: &str = r#"static char *katalab_text(size_t n, const char *alphabet, uint64_t seed) {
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
"#;

const PRINT_TEXT: &str = r#"static void katalab_string(const char *s) {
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
"#;

const LIST: &str = "static struct ListNode *katalab_list(const int64_t *a, size_t n) {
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
";

const PRINT_LIST: &str = r#"static void katalab_print_list(const struct ListNode *n) {
	putchar('[');
	for (size_t i = 0; n != NULL && i <= 100000; n = n->next, i++) {
		printf(i ? ",%lld" : "%lld", (long long)n->val);
	}
	putchar(']');
}
"#;

const TREE: &str =
    "static struct TreeNode *katalab_tree(const int64_t *v, const bool *present, size_t n) {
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
";

impl Program<'_> {
    pub(super) fn c(&self) -> String {
        let result = self.p.result.kind;
        let parts = [
            (self.generates(), MAKE),
            (self.makes_ints(), MAKE_INTS),
            (self.makes_text(), MAKE_TEXT),
            (matches!(result, Type::Text | Type::Texts), PRINT_TEXT),
            (self.takes(Type::List), LIST),
            (result == Type::List, PRINT_LIST),
            (self.uses(Type::Tree), TREE),
        ];
        let mut b = String::from("\n/* --- KataLab's harness: it calls your function. --- */\n");
        b += HEAD;
        b.extend(parts.iter().filter(|(wanted, _)| *wanted).map(|(_, p)| *p));
        b += "int main(void) {\n";
        for call in &self.calls {
            b += "\t{\n";
            let mut args = Vec::new();
            for (k, (p, a)) in self.pairs(call).enumerate() {
                b += &argument(p.kind, &format!("a{k}"), a, &mut args);
            }
            // The call is timed alone; printing comes after it.
            b += "\t\tstruct timespec t;\n\t\ttimespec_get(&t, TIME_UTC);\n";
            b += &take(result, &self.p.function, args);
            b += "\t\tint64_t ms = katalab_ms(&t);\n";
            let (n, marker) = (call.case, c_string(self.marker));
            b += &format!("\t\tprintf(\"%s[{n},\", {marker});\n");
            b += print(result);
            b += "\t\tprintf(\",%lld]\\n\", (long long)ms);\n\t\tfflush(stdout);\n\t}\n";
        }
        b + "\treturn 0;\n}\n"
    }
}

fn int(v: &Json) -> String {
    match v.number() {
        "-9223372036854775808" => "INT64_MIN".to_owned(),
        n => format!("INT64_C({n})"),
    }
}

/// Declares what an argument needs and adds what the call gets for it.
fn argument(kind: Type, name: &str, a: &Arg, call: &mut Vec<String>) -> String {
    let v = match a {
        Arg::Value(v) => v,
        Arg::Ints {
            count,
            min,
            max,
            seed,
        } => {
            call.extend([name.to_owned(), count.to_string()]);
            return format!(
                "\t\tint64_t *{name} = katalab_ints({count}, INT64_C({min}), INT64_C({max}), UINT64_C({seed}));\n"
            );
        }
        Arg::Text {
            length,
            alphabet,
            seed,
        } => {
            call.push(name.to_owned());
            let alphabet = c_string(alphabet);
            return format!(
                "\t\tchar *{name} = katalab_text({length}, {alphabet}, UINT64_C({seed}));\n"
            );
        }
    };
    let n = v.items().len();
    let declared = |kind: &str, all: String| match n {
        0 => format!("\t\t{kind} *{name} = NULL;\n"),
        _ => format!("\t\t{kind} {name}[] = {{{all}}};\n"),
    };
    match kind {
        Type::Int => call.push(int(v)),
        Type::Bool => call.push(v.is_true().to_string()),
        Type::Text => call.push(c_string(v.text())),
        Type::Ints => {
            call.extend([name.to_owned(), n.to_string()]);
            return declared("const int64_t", joined(v, int));
        }
        Type::List => {
            call.push(format!("katalab_list({name}, {n})"));
            return declared("const int64_t", joined(v, int));
        }
        Type::Texts => {
            call.extend([name.to_owned(), n.to_string()]);
            let all = joined(v, |x| c_string(x.text()));
            return declared("const char *const", all);
        }
        Type::Grid => {
            let cols = v.items().first().map_or(0, |r| r.items().len()).max(1);
            call.extend([n.to_string(), cols.to_string(), name.to_owned()]);
            let rows = match n {
                0 => "{0}".to_owned(),
                _ => joined(v, |r| format!("{{{}}}", joined(r, int))),
            };
            let n = n.max(1);
            return format!("\t\tint64_t {name}[{n}][{cols}] = {{{rows}}};\n");
        }
        Type::Tree if n == 0 => call.push("NULL".to_owned()),
        Type::Tree => {
            call.push(format!("katalab_tree({name}_v, {name}_p, {n})"));
            let values = joined(v, |x| match x {
                Json::Null => "0".to_owned(),
                x => int(x),
            });
            let present = joined(v, |x| (*x != Json::Null).to_string());
            return format!(
                "\t\tconst int64_t {name}_v[] = {{{values}}};\n\t\tconst bool {name}_p[] = {{{present}}};\n"
            );
        }
    }
    String::new()
}

/// Calls the function and takes what it returns.
fn take(result: Type, function: &str, mut call: Vec<String>) -> String {
    let (before, r, more): (_, _, &[&str]) = match result {
        Type::Int => ("", "int64_t r", &[]),
        Type::Bool => ("", "bool r", &[]),
        Type::Text => ("", "char *r", &[]),
        Type::Ints => ("\t\tsize_t n = 0;\n", "int64_t *r", &["&n"]),
        Type::Texts => ("\t\tsize_t n = 0;\n", "char **r", &["&n"]),
        Type::Grid => (
            "\t\tsize_t rows = 0, cols = 0;\n",
            "int64_t *r",
            &["&rows", "&cols"],
        ),
        Type::List => ("", "struct ListNode *r", &[]),
        Type::Tree => return String::new(), // no problem returns one
    };
    call.extend(more.iter().map(|m| (*m).to_owned()));
    format!("{before}\t\t{r} = {function}({});\n", call.join(", "))
}

/// Prints the result as JSON and frees it.
fn print(result: Type) -> &'static str {
    match result {
        Type::Int => "\t\tprintf(\"%lld\", (long long)r);\n",
        Type::Bool => "\t\tfputs(r ? \"true\" : \"false\", stdout);\n",
        Type::Text => "\t\tkatalab_string(r);\n\t\tfree(r);\n",
        Type::Ints => {
            r#"		putchar('[');
		for (size_t i = 0; r != NULL && i < n; i++) {
			printf(i ? ",%lld" : "%lld", (long long)r[i]);
		}
		putchar(']');
		free(r);
"#
        }
        Type::Texts => {
            r#"		putchar('[');
		for (size_t i = 0; r != NULL && i < n; i++) {
			if (i > 0) {
				putchar(',');
			}
			katalab_string(r[i]);
			free(r[i]);
		}
		putchar(']');
		free(r);
"#
        }
        Type::Grid => {
            r#"		putchar('[');
		for (size_t i = 0; r != NULL && i < rows; i++) {
			if (i > 0) {
				putchar(',');
			}
			putchar('[');
			for (size_t j = 0; j < cols; j++) {
				printf(j ? ",%lld" : "%lld", (long long)r[i * cols + j]);
			}
			putchar(']');
		}
		putchar(']');
		free(r);
"#
        }
        Type::List => "\t\tkatalab_print_list(r);\n",
        Type::Tree => "",
    }
}
