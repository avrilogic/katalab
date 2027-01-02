//! The whole programs are compared with what the runner makes of them in
//! crates/runner/tests. These are small ones, letter by letter.

use super::super::{Case, Harness};
use super::*;

const LANGUAGES: [&str; 5] = ["rust", "c", "go", "python", "cpp"];

fn param(name: &str, kind: Type) -> Param {
    Param {
        name: name.into(),
        kind,
    }
}

fn plain(args: &[&str]) -> Case {
    Case {
        args: args.iter().map(|a| Json::parse(a).unwrap()).collect(),
        ..Case::default()
    }
}

/// The harness from its main function on, which is what hangs on the case.
fn calls(language: &str, p: &Problem) -> String {
    let (source, files) = Writer
        .compose(language, "<mine>", p, &[p.cases.len() - 1], "M{1}")
        .unwrap();
    let Some(all) = source.strip_prefix("<mine>").filter(|s| !s.is_empty()) else {
        let (_, main) = files["harness.go"].split_once("func main() {\n").unwrap();
        return main.to_owned();
    };
    let begin = match language {
        "python" => "_katalab_a = ",
        "rust" => "fn main() {\n",
        "c" => "int main(void) {\n",
        _ => "int main() {\n",
    };
    all.split_once(begin).unwrap().1.to_owned()
}

/// Every type that is an argument, and a name of two words.
fn everything() -> Problem {
    Problem {
        function: "two_words".into(),
        params: vec![
            param("nums", Type::Ints),
            param("words", Type::Texts),
            param("grid", Type::Grid),
            param("flag", Type::Bool),
            param("text", Type::Text),
            param("k", Type::Int),
            param("head", Type::List),
            param("root", Type::Tree),
        ],
        result: param("", Type::List),
        cases: vec![plain(&[
            "[1,2]",
            r#"["a","<"]"#,
            "[[7,8],[9,10]]",
            "true",
            r#""é'\"\n""#,
            "-9223372036854775808",
            "[3]",
            "[5,null,8]",
        ])],
        ..Problem::default()
    }
}

#[test]
fn python() {
    let want = r#""[[1,2],[\"a\",\"\\u003c\"],[[7,8],[9,10]],true,\"é'\\\"\\n\",-9223372036854775808,[3],[5,null,8]]")
_katalab_c = [_katalab_a[0], _katalab_a[1], _katalab_a[2], _katalab_a[3], _katalab_a[4], _katalab_a[5], _katalab_list(_katalab_a[6]), _katalab_tree(_katalab_a[7])]
_katalab_t = _katalab_time.perf_counter()
_katalab_r = _katalab_from_list(two_words(*_katalab_c))
_katalab_ms = int((_katalab_time.perf_counter() - _katalab_t) * 1000)
print("M{1}" + _katalab_json.dumps([0, _katalab_r, _katalab_ms], separators=(',', ':')), flush=True)
"#;
    let got = calls("python", &everything());
    assert_eq!(got, format!("_katalab_json.loads({want}"));
}

#[test]
fn go() {
    let want = r#"	a0_0 := []int{1, 2}
	a0_1 := []string{"a", "<"}
	a0_2 := [][]int{{7, 8}, {9, 10}}
	a0_3 := true
	a0_4 := "é'\"\n"
	a0_5 := -9223372036854775808
	a0_6 := katalabList([]int{3})
	a0_7 := katalabTree([]*int{katalabInt(5), nil, katalabInt(8)})
	t0 := time.Now()
	r0 := katalabFromList(twoWords(a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7))
	katalabOut(0, r0, t0)
}
"#;
    assert_eq!(calls("go", &everything()), want);
}

#[test]
fn rust() {
    let want = r#"    {
        let a0 = vec![1i64, 2i64];
        let a1 = vec![String::from("a"), String::from("<")];
        let a2 = vec![vec![7i64, 8i64], vec![9i64, 10i64]];
        let a3 = true;
        let a4 = String::from("é'\"\n");
        let a5 = -9223372036854775808i64;
        let a6 = katalab_list(&vec![3i64]);
        let a7 = katalab_tree(&[Some(5i64), None, Some(8i64)]);
        let t = std::time::Instant::now();
        let r = katalab_from_list(two_words(a0, a1, a2, a3, a4, a5, a6, a7));
        let ms = t.elapsed().as_millis();
        println!("M{{1}}[0,{},{}]", r.katalab_json(), ms);
    }
}
"#;
    assert_eq!(calls("rust", &everything()), want);
}

#[test]
fn cpp() {
    let want = r#"	{
		auto a0 = std::vector<long long>{1LL, 2LL};
		auto a1 = std::vector<std::string>{std::string("a"), std::string("<")};
		auto a2 = std::vector<std::vector<long long>>{std::vector<long long>{7LL, 8LL}, std::vector<long long>{9LL, 10LL}};
		auto a3 = true;
		auto a4 = std::string("\303\251'\"\n");
		auto a5 = (-9223372036854775807LL - 1);
		auto a6 = katalab_list(std::vector<long long>{3LL});
		auto a7 = katalab_tree(std::vector<long long>{5LL, 0LL, 8LL}, std::vector<bool>{true, false, true});
		auto t = std::chrono::steady_clock::now();
		auto r = katalab_from_list(two_words(a0, a1, a2, a3, a4, a5, a6, a7));
		long long ms = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now() - t).count();
		std::cout << "M{1}" << "[0," << katalab_json(r) << "," << ms << "]" << std::endl;
	}
	return 0;
}
"#;
    assert_eq!(calls("cpp", &everything()), want);
}

#[test]
fn c() {
    let want = r#"	{
		const int64_t a0[] = {INT64_C(1), INT64_C(2)};
		const char *const a1[] = {"a", "<"};
		int64_t a2[2][2] = {{INT64_C(7), INT64_C(8)}, {INT64_C(9), INT64_C(10)}};
		const int64_t a6[] = {INT64_C(3)};
		const int64_t a7_v[] = {INT64_C(5), 0, INT64_C(8)};
		const bool a7_p[] = {true, false, true};
		struct timespec t;
		timespec_get(&t, TIME_UTC);
		struct ListNode *r = two_words(a0, 2, a1, 2, 2, 2, a2, true, "\303\251'\"\n", INT64_MIN, katalab_list(a6, 1), katalab_tree(a7_v, a7_p, 3));
		int64_t ms = katalab_ms(&t);
		printf("%s[0,", "M{1}");
		katalab_print_list(r);
		printf(",%lld]\n", (long long)ms);
		fflush(stdout);
	}
	return 0;
}
"#;
    assert_eq!(calls("c", &everything()), want);
}

/// A large case is made where it is needed.
#[test]
fn a_large_case() {
    let generate = vec![
        Gen::Ints {
            count: 9,
            min: -1,
            max: 1,
            seed: 7,
        },
        Gen::Text {
            length: 8,
            alphabet: "ab".into(),
            seed: 6,
        },
        Gen::Value(Json::Number("5".into())),
    ];
    let p = Problem {
        function: "f".into(),
        params: vec![
            param("a", Type::Ints),
            param("b", Type::Text),
            param("c", Type::Int),
        ],
        cases: vec![Case {
            generate,
            ..Case::default()
        }],
        ..Problem::default()
    };
    for (language, made) in [
        (
            "python",
            r#"_katalab_c = [_katalab_ints(9, -1, 1, 7), _katalab_text(8, "ab", 6), _katalab_a[2]]"#,
        ),
        ("go", r#"a0_1 := katalabText(8, "ab", 6)"#),
        ("rust", "let a0 = katalab_ints(9, -1i64, 1i64, 7u64);"),
        ("cpp", "auto a0 = katalab_ints(9, -1LL, 1LL, UINT64_C(7));"),
        ("c", "int64_t r = f(a0, 9, a1, INT64_C(5));"),
    ] {
        let got = calls(language, &p);
        assert!(got.contains(made), "{language}: {got}");
    }
}

#[test]
fn no_program() {
    let mut p = everything();
    let e = Writer.compose("cobol", "", &p, &[0], "M").unwrap_err();
    assert_eq!(e.to_string(), r#"no harness for "cobol""#);
    p.params.pop();
    for language in LANGUAGES {
        let e = Writer.compose(language, "", &p, &[0], "M").unwrap_err();
        assert_eq!(e.to_string(), "case 0 has 8 arguments for 7 parameters");
    }
}
