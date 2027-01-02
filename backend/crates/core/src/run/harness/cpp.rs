//! The harness in C++.

use super::{Arg, Json, Program, Type, c_string, joined};

const HEAD: &str = r#"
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
"#;

const MAKE: &str = "inline std::uint64_t katalab_next(std::uint64_t &state) {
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
";

const LIST: &str = "inline ListNode *katalab_list(const std::vector<long long> &a) {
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
";

const TREE: &str = "inline TreeNode *katalab_tree(const std::vector<long long> &v, const std::vector<bool> &present) {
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
";

impl Program<'_> {
    pub(super) fn cpp(&self) -> String {
        let mut b = HEAD.to_owned();
        if self.generates() {
            b += MAKE;
        }
        if self.uses(Type::List) {
            b += LIST;
        }
        if self.uses(Type::Tree) {
            b += TREE;
        }
        b += "int main() {\n";
        for call in &self.calls {
            b += "\t{\n";
            let mut names = Vec::new();
            for (k, (p, a)) in self.pairs(call).enumerate() {
                b += &format!("\t\tauto a{k} = {};\n", argument(p.kind, a));
                names.push(format!("a{k}"));
            }
            let mut res = format!("{}({})", self.p.function, names.join(", "));
            if self.p.result.kind == Type::List {
                res = format!("katalab_from_list({res})");
            }
            b += "\t\tauto t = std::chrono::steady_clock::now();\n";
            b += &format!("\t\tauto r = {res};\n");
            b += "\t\tlong long ms = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now() - t).count();\n";
            let (marker, n) = (c_string(self.marker), call.case);
            b += &format!(
                "\t\tstd::cout << {marker} << \"[{n},\" << katalab_json(r) << \",\" << ms << \"]\" << std::endl;\n\t}}\n"
            );
        }
        b + "\treturn 0;\n}\n"
    }
}

/// A long long literal; the smallest one is written as an expression, as its digits alone
/// do not fit and g++ warns.
fn int(v: &Json) -> String {
    match v.number() {
        "-9223372036854775808" => "(-9223372036854775807LL - 1)".to_owned(),
        n => format!("{n}LL"),
    }
}

fn ints(v: &Json) -> String {
    format!("std::vector<long long>{{{}}}", joined(v, int))
}

fn string(s: &str) -> String {
    format!("std::string({})", c_string(s))
}

fn argument(kind: Type, a: &Arg) -> String {
    let v = match a {
        Arg::Value(v) => v,
        Arg::Ints {
            count,
            min,
            max,
            seed,
        } => return format!("katalab_ints({count}, {min}LL, {max}LL, UINT64_C({seed}))"),
        Arg::Text {
            length,
            alphabet,
            seed,
        } => {
            let alphabet = c_string(alphabet);
            return format!("katalab_text({length}, {alphabet}, UINT64_C({seed}))");
        }
    };
    match kind {
        Type::Int => int(v),
        Type::Bool => v.is_true().to_string(),
        Type::Text => string(v.text()),
        Type::Ints => ints(v),
        Type::Texts => {
            let all = joined(v, |x| string(x.text()));
            format!("std::vector<std::string>{{{all}}}")
        }
        Type::Grid => {
            let rows = joined(v, ints);
            format!("std::vector<std::vector<long long>>{{{rows}}}")
        }
        Type::List => format!("katalab_list({})", ints(v)),
        Type::Tree => {
            let nodes = joined(v, |x| match x {
                Json::Null => "0LL".to_owned(),
                x => int(x),
            });
            let present = joined(v, |x| (*x != Json::Null).to_string());
            format!(
                "katalab_tree(std::vector<long long>{{{nodes}}}, std::vector<bool>{{{present}}})"
            )
        }
    }
}
