
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn write_source(source: &str) -> String {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = std::env::temp_dir().join(format!(
        "damn_test_{}_{}.damn",
        std::process::id(),
        id
    ));

    fs::write(&path, source).expect("Gagal membuat file test DAMN");

    path.to_string_lossy().into_owned()
}

fn run_damn(source: &str) -> std::process::Output {
    let path = write_source(source);

    let output = Command::new(env!("CARGO_BIN_EXE_damn"))
        .arg(&path)
        .output()
        .expect("Gagal menjalankan executable DAMN");

    let _ = fs::remove_file(path);

    output
}

fn assert_stdout(source: &str, expected: &str) {
    let output = run_damn(source);

    assert!(
        output.status.success(),
        "Program DAMN gagal.\nSTDERR:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let actual = String::from_utf8(output.stdout).expect("Output bukan UTF-8");
    assert_eq!(actual, expected);
}

fn assert_error(source: &str, expected_message: &str) {
    let output = run_damn(source);

    assert!(
        !output.status.success(),
        "Program seharusnya gagal, tetapi berhasil. STDOUT: {}",
        String::from_utf8_lossy(&output.stdout)
    );

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        stderr.contains(expected_message),
        "Pesan error tidak cocok.\nDicari: {expected_message}\nDiterima:\n{stderr}"
    );
}

fn run_damn_with_input(source: &str, input: &str) -> (String, String, bool) {
    let path = write_source(source);

    let mut child = Command::new(env!("CARGO_BIN_EXE_damn"))
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Gagal menjalankan executable DAMN");

    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();

    let output = child.wait_with_output().unwrap();
    let _ = fs::remove_file(path);

    (
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
        output.status.success(),
    )
}

macro_rules! output_tests {
    ($( $name:ident => ($source:expr, $expected:expr); )*) => {
        $(
            #[test]
            fn $name() {
                assert_stdout($source, $expected);
            }
        )*
    };
}

macro_rules! error_tests {
    ($( $name:ident => ($source:expr, $message:expr); )*) => {
        $(
            #[test]
            fn $name() {
                assert_error($source, $message);
            }
        )*
    };
}

// 1–10: Variables and constants
output_tests! {
    variable_integer => ("let number = 42\nprint(number)", "42\n");
    variable_string => ("let name = \"DAMN\"\nprint(name)", "DAMN\n");
    variable_boolean_true => ("let active = true\nprint(active)", "true\n");
    variable_boolean_false => ("let active = false\nprint(active)", "false\n");
    variable_null => ("let value = null\nprint(value)", "null\n");
    variable_reassignment => ("let score = 10\nscore = 25\nprint(score)", "25\n");
    variable_reassignment_expression => ("let score = 10\nscore = score + 5\nprint(score)", "15\n");
    variable_two_names => ("let a = 7\nlet b = 9\nprint(a)\nprint(b)", "7\n9\n");
    constant_read => ("const limit = 100\nprint(limit)", "100\n");
    variable_shadow_not_supported_but_distinct_names => ("let first = 3\nlet second = first + 4\nprint(second)", "7\n");
}

// 11–25: Arithmetic and precedence
output_tests! {
    arithmetic_add => ("print(8 + 5)", "13\n");
    arithmetic_subtract => ("print(8 - 5)", "3\n");
    arithmetic_multiply => ("print(8 * 5)", "40\n");
    arithmetic_divide => ("print(8 / 2)", "4\n");
    arithmetic_negative_result => ("print(5 - 12)", "-7\n");
    arithmetic_unary_negative => ("print(-12)", "-12\n");
    arithmetic_float => ("print(1.5 + 2.25)", "3.75\n");
    arithmetic_precedence_multiply => ("print(2 + 3 * 4)", "14\n");
    arithmetic_parentheses => ("print((2 + 3) * 4)", "20\n");
    arithmetic_left_associative => ("print(20 - 5 - 3)", "12\n");
    arithmetic_division_before_addition => ("print(10 + 8 / 2)", "14\n");
    arithmetic_nested_parentheses => ("print((2 + 3) * (4 + 1))", "25\n");
    arithmetic_variable_expression => ("let a = 6\nlet b = 7\nprint(a * b + 2)", "44\n");
    arithmetic_numeric_string_conversion => ("print(\"12\" + \"3\")", "123\n");
    arithmetic_string_number_math => ("print(\"12\" + 3)", "15\n");
}

// 26–35: Strings and interpolation
output_tests! {
    string_empty => ("print(\"\")", "\n");
    string_spaces => ("print(\"hello world\")", "hello world\n");
    string_concatenation => ("print(\"hello\" + \" world\")", "hello world\n");
    string_interpolation_name => ("let name = \"Nia\"\nprint(\"Hello {name}\")", "Hello Nia\n");
    string_interpolation_number => ("let age = 14\nprint(\"Age: {age}\")", "Age: 14\n");
    string_interpolation_multiple => ("let first = \"A\"\nlet last = \"B\"\nprint(\"{first}-{last}\")", "A-B\n");
    string_interpolation_unknown_preserved => ("print(\"{missing}\")", "{missing}\n");
    string_interpolation_repeated => ("let x = 5\nprint(\"{x} + {x}\")", "5 + 5\n");
    string_interpolation_in_function => ("def greet(name):\n    print(\"Hi {name}\")\ngreet(\"DAMN\")", "Hi DAMN\n");
    string_interpolation_global_in_function => ("let title = \"DAMN\"\ndef show():\n    print(\"Language: {title}\")\nshow()", "Language: DAMN\n");
}

// 36–45: Booleans, comparisons, and logical operators
output_tests! {
    boolean_not_true => ("print(not true)", "false\n");
    boolean_not_false => ("print(not false)", "true\n");
    boolean_and_true => ("print(true and true)", "true\n");
    boolean_and_false => ("print(true and false)", "false\n");
    boolean_or_true => ("print(false or true)", "true\n");
    boolean_or_false => ("print(false or false)", "false\n");
    comparison_equal => ("print(5 == 5)", "true\n");
    comparison_not_equal => ("print(5 != 3)", "true\n");
    comparison_less => ("print(3 < 5)", "true\n");
    comparison_greater_equal => ("print(5 >= 5)", "true\n");
}

// 46–55: Conditional statements
output_tests! {
    condition_if_true => ("if true:\n    print(\"yes\")", "yes\n");
    condition_if_false_else => ("if false:\n    print(\"wrong\")\nelse:\n    print(\"right\")", "right\n");
    condition_if_else_true => ("let n = 8\nif n > 5:\n    print(\"big\")\nelse:\n    print(\"small\")", "big\n");
    condition_elif_first => ("let n = 2\nif n == 1:\n    print(\"one\")\nelif n == 2:\n    print(\"two\")\nelse:\n    print(\"other\")", "two\n");
    condition_elif_second => ("let n = 3\nif n == 1:\n    print(\"one\")\nelif n == 2:\n    print(\"two\")\nelif n == 3:\n    print(\"three\")\nelse:\n    print(\"other\")", "three\n");
    condition_else_after_elifs => ("let n = 9\nif n == 1:\n    print(\"one\")\nelif n == 2:\n    print(\"two\")\nelse:\n    print(\"other\")", "other\n");
    condition_nested_if => ("if true:\n    if true:\n        print(\"nested\")", "nested\n");
    condition_nested_else => ("if true:\n    if false:\n        print(\"wrong\")\n    else:\n        print(\"nested else\")", "nested else\n");
    condition_numeric_truthy => ("if 1:\n    print(\"truthy\")", "truthy\n");
    condition_empty_string_falsey => ("if \"\":\n    print(\"wrong\")\nelse:\n    print(\"empty\")", "empty\n");
}

// 56–65: Loops and ranges
output_tests! {
    loop_range_zero_to_two => ("for i in range(3):\n    print(i)", "0\n1\n2\n");
    loop_range_start_end => ("for i in range(2, 5):\n    print(i)", "2\n3\n4\n");
    loop_range_step => ("for i in range(0, 6, 2):\n    print(i)", "0\n2\n4\n");
    loop_range_negative_step => ("for i in range(5, 0, -2):\n    print(i)", "5\n3\n1\n");
    loop_range_empty => ("for i in range(0):\n    print(i)\nprint(\"done\")", "done\n");
    loop_while_three_times => ("let i = 0\nwhile i < 3:\n    print(i)\n    i = i + 1", "0\n1\n2\n");
    loop_while_initially_false => ("let i = 5\nwhile i < 3:\n    print(i)\nprint(\"done\")", "done\n");
    loop_nested_for => ("for i in range(2):\n    for j in range(2):\n        print(i * 10 + j)", "0\n1\n10\n11\n");
    loop_list_iteration => ("for item in [4, 5, 6]:\n    print(item)", "4\n5\n6\n");
    loop_accumulator => ("let total = 0\nfor i in range(1, 5):\n    total = total + i\nprint(total)", "10\n");
}

// 66–75: Functions and return behavior currently supported
output_tests! {
    function_no_arguments => ("def greet():\n    print(\"hello\")\ngreet()", "hello\n");
    function_one_argument => ("def show(x):\n    print(x)\nshow(9)", "9\n");
    function_two_arguments => ("def add(a, b):\n    print(a + b)\nadd(4, 6)", "10\n");
    function_return_number => ("def answer():\n    return 42\nprint(answer())", "42\n");
    function_return_string => ("def answer():\n    return \"yes\"\nprint(answer())", "yes\n");
    function_return_expression => ("def add(a, b):\n    return a + b\nprint(add(10, 20))", "30\n");
    function_nested_call => ("def double(x):\n    return x * 2\ndef plus_one(x):\n    return x + 1\nprint(plus_one(double(4)))", "9\n");
    function_local_parameter => ("let x = 100\ndef show(x):\n    print(x)\nshow(5)\nprint(x)", "5\n100\n");
    function_global_read => ("let value = 12\ndef show():\n    print(value)\nshow()", "12\n");
    function_default_null_return => ("def nothing():\n    print(\"called\")\nprint(nothing())", "called\nnull\n");
}

// 76–85: Built-in functions and data handling
output_tests! {
    builtin_int_from_string => ("print(int(\"42\"))", "42\n");
    builtin_int_from_float => ("print(int(3.9))", "3\n");
    builtin_float_from_string => ("print(float(\"3.5\"))", "3.5\n");
    builtin_float_from_integer => ("print(float(7))", "7\n");
    builtin_str_from_integer => ("print(str(123))", "123\n");
    builtin_str_from_boolean => ("print(str(true))", "true\n");
    list_iteration_strings => ("for item in [\"a\", \"b\"]:\n    print(item)", "a\nb\n");
    list_iteration_empty => ("for item in []:\n    print(item)\nprint(\"empty\")", "empty\n");
    list_concatenation_iteration => ("for item in [1] + [2, 3]:\n    print(item)", "1\n2\n3\n");
}

// 86–100: Errors and edge cases
error_tests! {
    error_undefined_variable => ("print(unknown_name)", "tidak ditemukan");
    error_assignment_undefined_variable => ("missing = 10", "tidak ditemukan");
    error_duplicate_variable => ("let x = 1\nlet x = 2", "sudah ada");
    error_constant_assignment => ("const x = 1\nx = 2", "konstanta");
    error_division_by_zero => ("print(10 / 0)", "membagi dengan nol");
    error_unknown_function => ("unknown_function()", "tidak ditemukan");
    error_function_too_few_arguments => ("def add(a, b):\n    return a + b\nadd(1)", "membutuhkan 2 argumen");
    error_function_too_many_arguments => ("def show(a):\n    print(a)\nshow(1, 2)", "membutuhkan 1 argumen");
    error_int_invalid_string => ("print(int(\"abc\"))", "Cannot convert");
    error_range_zero_step => ("for i in range(0, 5, 0):\n    print(i)", "Step range tidak boleh nol");
    error_range_too_many_arguments => ("print(range(1, 2, 3, 4))", "range() menerima 1 sampai 3 argumen");
    error_for_non_iterable => ("for i in 5:\n    print(i)", "tidak bisa digunakan dalam for");
    error_indexing_not_implemented_in_parser => ("let items = [1, 2]\nprint(items[0])", "Butuh ')' setelah print");
    error_missing_print_parenthesis => ("print 5", "Butuh '('");
    error_invalid_expression => ("let x =", "Ekspresi tidak valid");
}

#[test]
fn input_reads_stdin() {
    let (stdout, stderr, success) = run_damn_with_input(
        "let answer = input()\nprint(answer)",
        "DAMN input test\n",
    );

    assert!(success, "DAMN gagal: {stderr}");
    assert_eq!(stdout, "DAMN input test\n");
}
