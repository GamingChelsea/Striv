use striv_jit::JitCompiler;
use striv_syntax::Parser;

fn parse_program(src: &str) -> striv_syntax::Program {
    Parser::new(src).parse_program()
}

fn run_i64(src: &str) -> i64 {
    let prog = parse_program(src);
    let mut jit = JitCompiler::new();
    let ptr = jit.compile_program(&prog);
    let f: extern "C" fn() -> i64 = unsafe { std::mem::transmute(ptr) };
    f()
}

#[test]
fn test_chained_string_methods() {
    let src = r#"
        fn main() -> int {
            let s = "  WarpDrive  ";
            let ok1 = s.trim().starts_with("Warp");
            let ok2 = s.trim().ends_with("Drive");
            let ok3 = s.trim().to_lower().contains("warp");
            let ok4 = s.trim().to_upper().contains("DRIVE");
            let ok5 = s.trim().replace("Warp", "Hyper").starts_with("Hyper");
            let n = "  42  ".trim().to_int();
            let l = "abc".len();
            let e1 = "".is_empty();
            let e2 = "x".is_empty();
            if ok1 && ok2 && ok3 && ok4 && ok5 && n == 42 && l == 3 && e1 && !e2 {
                return 1;
            }
            return 0;
        }
    "#;
    assert_eq!(run_i64(src), 1);
}

#[test]
fn test_vec_core_methods() {
    let src = r#"
        fn main() -> int {
            let mut v = [10, 20];
            v.push(30);
            let l1 = v.len();
            let popped = v.pop();
            let l2 = v.len();
            let ne = v.is_empty();
            v.clear();
            let l3 = v.len();
            let e = v.is_empty();
            if l1 == 3 && popped == 30 && l2 == 2 && !ne && l3 == 0 && e {
                return 1;
            }
            return 0;
        }
    "#;
    assert_eq!(run_i64(src), 1);
}

#[test]
fn test_structs_and_methods() {
    let src = r#"
        struct Point { x: int, y: int }
        impl Point {
            fn sum(self) -> int {
                return self.x + self.y;
            }
        }
        fn main() -> int {
            let p = Point { x: 15, y: 27 };
            return p.sum();
        }
    "#;
    assert_eq!(run_i64(src), 42);
}

#[test]
fn test_ecs_set_with_struct_var() {
    let src = r#"
        struct Pos { x: int, y: int }
        fn main() -> int {
            let mut w = Ecs::new();
            let e = w.spawn();
            let p = Pos { x: 7, y: 9 };
            w.set(e, p);
            return w.has(e, Pos);
        }
    "#;
    assert_eq!(run_i64(src), 1);
}

#[test]
fn test_graceful_error_on_unknown_method() {
    let src = r#"
        fn main() -> int {
            let x = 42;
            return x.nonexistent_method();
        }
    "#;
    let prog = parse_program(src);
    let mut jit = JitCompiler::new();
    let res = jit.try_compile_program(&prog);
    assert!(res.is_err(), "Expected Err for unknown method on int");
    let msg = res.unwrap_err();
    assert!(
        msg.contains("nonexistent_method"),
        "Unexpected error message: {msg}"
    );
}
